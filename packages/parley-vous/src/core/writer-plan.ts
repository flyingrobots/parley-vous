// Both the installed Node bundle and the Bun source export use this identity-checked bridge.
import type { DeclaredType, InvocationPlan, ToolDeclaration } from "../bridge.generated.ts";
import { loadBundledCore } from "../core-loader.ts";
import { exactNoHooks, plain, unwritablePlain } from "../write/exact.ts";
import type { EmittedType, ToolSpec } from "../write/tool.ts";
import { instantiateBridge, type Bridge, type Ports } from "./bridge.ts";
import { nodePorts } from "./node-host.ts";
import { response } from "./opened-run.ts";

export function loadWriterBridge(ports: Ports): Bridge {
  // The package exports dist/write.js for Node and src/write/index.ts for Bun.
  const path = new URL(import.meta.url).pathname.endsWith("/dist/write.js") ? "../core/" : "../../core/";
  return loadBundledCore(new URL(path, import.meta.url), module => instantiateBridge(module, ports));
}

let standaloneBridge: Bridge | undefined;

/** Call a port-free standalone bridge export on a cached, identity-verified core instance. */
export function callStandaloneBridge(invoke: (bridge: Bridge) => Uint8Array): Uint8Array {
  standaloneBridge ??= loadWriterBridge(nodePorts({ cwd: "/" }));
  try {
    return invoke(standaloneBridge);
  } catch (error) {
    standaloneBridge = undefined;
    throw error;
  }
}

/** Remember numeric literals that the host can no longer attest to exactly. */
export function inexactNumbers(value: unknown, path = "", found: string[] = []): string[] {
  if (typeof value === "number" && Number.isInteger(value) && !Number.isSafeInteger(value)) {
    found.push(path);
  } else if (value !== null && typeof value === "object") {
    for (const [key, item] of Object.entries(value)) {
      inexactNumbers(item, path + "/" + key.replaceAll("~", "~0").replaceAll("/", "~1"), found);
    }
  }
  return found;
}

export function declareTool(spec: ToolSpec): Uint8Array {
  const types = (declared: readonly EmittedType[]): DeclaredType[] => declared.map(type => {
    const pair = { id: type.id, version: type.version };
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
    tool: spec.name, version: spec.version, retention: spec.retention,
    commands: Object.entries(spec.commands).map(([name, command]) => ({
      name, intent: command.intent, effects: command.effects, secrets: [...(command.secrets ?? [])],
      emits: types(command.emits), ...(command.errors === undefined ? {} : { errors: types(command.errors) }),
    })),
  };
  return Buffer.from(exactNoHooks(declaration));
}

export function planInvocation(bridge: Bridge, declaration: Uint8Array, argv: readonly string[]): InvocationPlan {
  const plan = response<InvocationPlan>(bridge.planInvocation(declaration, Buffer.from(exactNoHooks({ argv }))));
  if (plan.outcome.code === "invocation.planned" && plan.selection) return plan;
  if (plan.outcome.code === "startup.unknown_command" && plan.humanOnFailure !== undefined) return plan;
  throw Object.assign(new TypeError(plan.outcome.code), { outcome: plan.outcome });
}
