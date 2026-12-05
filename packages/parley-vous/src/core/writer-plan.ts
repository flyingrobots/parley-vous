// Both the installed Node bundle and the Bun source export use this identity-checked bridge.
import type { DeclaredType, InvocationPlan, ToolDeclaration } from "../bridge.generated.ts";
import { loadBundledCore } from "../core-loader.ts";
import { exactJson, plain, unwritablePlain } from "../write/exact.ts";
import type { EmittedType, ToolSpec } from "../write/tool.ts";
import { instantiateBridge, type Bridge, type Ports } from "./bridge.ts";
import { nodePorts } from "./node-host.ts";
import { response } from "./opened-run.ts";

export function loadWriterBridge(ports: Ports): Bridge {
  // The package exports dist/write.js for Node and src/write/index.ts for Bun.
  const path = import.meta.url.endsWith("/dist/write.js") ? "../core/" : "../../core/";
  return loadBundledCore(new URL(path, import.meta.url), module => instantiateBridge(module, ports));
}

/** Remember numeric literals that the host can no longer attest to exactly. */
function inexactNumbers(value: unknown, path = "", found: string[] = []): string[] {
  if (typeof value === "number" && Number.isInteger(value) && !Number.isSafeInteger(value)) {
    found.push(path);
  } else if (value !== null && typeof value === "object") {
    for (const [key, item] of Object.entries(value)) {
      inexactNumbers(item, path + "/" + key.replaceAll("~", "~0").replaceAll("/", "~1"), found);
    }
  }
  return found;
}

export function declareTool(spec: ToolSpec, purpose: "start" | "selection" = "start"): Uint8Array {
  // Selection uses names. A tool's schema document is read during startup/discovery, where
  // its serialization error can still be reported in the run and receipt.
  const types = (declared: readonly EmittedType[]): DeclaredType[] => declared.map(type => {
    const pair = { id: type.id, version: type.version };
    if (purpose === "selection") return pair;
    try {
      const document = type.schema;
      if (document === undefined) return pair;
      const copy = plain(document, "schema");
      if (copy && typeof copy === "object" && !Array.isArray(copy) && !unwritablePlain(copy, false)) {
        const uncertain = inexactNumbers(copy);
        return { ...pair, schema: copy as Record<string, unknown>, ...(uncertain.length ? { inexactNumbers: uncertain } : {}) };
      }
    } catch { /* A getter, toJSON or cyclic value could not produce the declared document. */ }
    return { ...pair, schemaUnreadable: true };
  });
  const declaration: ToolDeclaration = {
    tool: spec.name, version: spec.version, ...(purpose === "start" ? { retention: spec.retention } : {}),
    commands: Object.entries(spec.commands).map(([name, command]) => ({
      name, intent: command.intent, effects: command.effects, secrets: [...(command.secrets ?? [])],
      emits: types(command.emits), ...(command.errors === undefined ? {} : { errors: types(command.errors) }),
    })),
  };
  return Buffer.from(exactJson(declaration));
}

export function planInvocation(bridge: Bridge, declaration: Uint8Array, argv: readonly string[]): InvocationPlan {
  const plan = response<InvocationPlan>(bridge.planInvocation(declaration, Buffer.from(exactJson({ argv }))));
  if (plan.outcome.code === "invocation.planned" && plan.selection) return plan;
  if (plan.outcome.code === "startup.unknown_command" && plan.humanOnFailure !== undefined) return plan;
  throw Object.assign(new TypeError(plan.outcome.code), { outcome: plan.outcome });
}

/** The public writer uses the same selection that the core-backed session asks for before start. */
export function planPublicInvocation(spec: ToolSpec, argv: readonly string[], cwd: string): InvocationPlan {
  return planInvocation(loadWriterBridge(nodePorts({ cwd })), declareTool(spec, "selection"), argv);
}
