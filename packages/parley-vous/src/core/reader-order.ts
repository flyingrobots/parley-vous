// JSON object insertion order is observable through the public reader. The core owns every
// admitted value but uses sorted maps. Keep the source's member names as the real ports read
// them so materialising a merged record can reproduce that order without reopening its file.
import { createHash } from "node:crypto";
import { ChunkLineAccumulator as LineBuffer } from "./host-helpers.ts";
import type { Load, LoadedRecord, SidecarResolution } from "../read/load.ts";
import type { Ports } from "./ports.ts";

type TransportRecord = LoadedRecord & { restoredBy?: readonly number[] };
type TransportSidecar = SidecarResolution & { matchesRecord?: boolean; disagrees?: boolean };
const provenance = new WeakMap<LoadedRecord, readonly number[]>();
const sidecarMatches = new WeakMap<SidecarResolution, { matchesRecord: boolean; disagrees: boolean }>();

export function restoredBy(record: LoadedRecord): readonly number[] | undefined {
  return provenance.get(record);
}

export function sidecarMatch(sidecar: SidecarResolution): { matchesRecord: boolean; disagrees: boolean } {
  return sidecarMatches.get(sidecar) ?? { matchesRecord: true, disagrees: false };
}

function detachProvenance(record: TransportRecord): void {
  if (record.restoredBy === undefined) return;
  provenance.set(record, record.restoredBy);
  delete record.restoredBy;
}

function detachSidecarMatch(sidecar: TransportSidecar): void {
  if (sidecar.matchesRecord === undefined && sidecar.disagrees === undefined) return;
  sidecarMatches.set(sidecar, {
    matchesRecord: sidecar.matchesRecord ?? true,
    disagrees: sidecar.disagrees ?? false,
  });
  delete sidecar.matchesRecord;
  delete sidecar.disagrees;
}

type Layout = ReadonlyMap<string, Layout | undefined>;
function layout(value: unknown, depth = 0): Layout | undefined {
  if (value === null || typeof value !== "object" || depth > 127) return undefined;
  const shape = new Map<string, Layout | undefined>();
  for (const [key, child] of Object.entries(value)) {
    const nested = layout(child, depth + 1);
    if (!Array.isArray(value) || nested) shape.set(key, nested);
  }
  return shape.size ? shape : undefined;
}

function readLayout(text: string): Layout | undefined {
  // Numeric values from this parse are discarded. Only the verified result supplies field values.
  if (!text.trimStart().startsWith("{")) return undefined;
  try { return layout(JSON.parse(text)); } catch { return undefined; }
}

function arrange(value: unknown, shape: Layout | undefined): unknown {
  if (!shape || value === null || typeof value !== "object") return value;
  if (Array.isArray(value)) return value.map((child, i) => arrange(child, shape.get(String(i))));
  const object = value as Record<string, unknown>;
  const keys = [...shape.keys()].filter(key => Object.hasOwn(object, key));
  for (const key of Object.keys(object)) if (!shape.has(key)) keys.push(key);
  return Object.fromEntries(keys.map(key => [key, arrange(object[key], shape.get(key))]));
}

export function captureReadOrder(ports: Ports) {
  const receipts = new Map<string, (Layout | undefined)[]>();
  const buffers = new Map<string, LineBuffer>();
  const sidecars = new Map<string, Layout>();
  const { read, readAt } = ports;
  ports.read = path => {
    const result = read(path);
    if ("ok" in result) {
      const shape = readLayout(new TextDecoder().decode(result.ok));
      if (shape) sidecars.set(createHash("sha256").update(result.ok).digest("hex"), shape);
    }
    return result;
  };
  ports.readAt = (path, window) => {
    const result = readAt(path, window);
    if (!("ok" in result) || !result.ok.length) {
      buffers.delete(path);
      return result;
    }
    if (window.offset === 0n) {
      receipts.set(path, []);
      buffers.set(path, new LineBuffer());
    }
    const lines = receipts.get(path);
    const buffer = buffers.get(path);
    if (lines && buffer) for (const line of buffer.push(result.ok)) lines.push(readLayout(line.raw));
    return result;
  };
  function recordOrder(record: Record<string, unknown>, file: string, line: number, digest?: string): Record<string, unknown> {
    const shape = digest ? sidecars.get(digest) : receipts.get(file)?.[line - 1];
    return arrange(record, shape) as Record<string, unknown>;
  }
  function restore(load: Load): void {
    for (const bundle of load.bundles) {
      // A restored record reports the line of its sidecar event, not a line inside the stored file.
      const pointers = new Map(bundle.records.filter(r => r.event === "sidecar").map(r => [r.seq, r]));
      const restored = new Map<string, Layout>();
      for (const s of bundle.sidecars) {
        detachSidecarMatch(s);
        const pointer = pointers.get(s.seq);
        const shape = s.state === "intact" && s.actual ? sidecars.get(s.actual.sha256) : undefined;
        if (pointer && shape) restored.set(`${pointer.line}/${pointer.file}`, shape);
      }
      for (const entry of bundle.records) {
        detachProvenance(entry);
        const shape = entry.fromSidecar
          ? restored.get(`${entry.line}/${entry.file}`)
          : receipts.get(entry.file)?.[entry.line - 1];
        if (shape) Object.assign(entry, { record: arrange(entry.record, shape) });
      }
    }
  }
  return { recordOrder, restore };
}
