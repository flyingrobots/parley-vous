import { resolve } from "node:path";
import type { ReadAuthority } from "../../src/bridge.generated.ts";
import {
  loadReceipts as realLoadReceipts,
  openRecords as realOpenRecords,
  queryReceipts as realQueryReceipts,
  readHistorySegment as realReadHistorySegment,
  readReceiptFile as realReadReceiptFile,
  type LoadOptions,
  type OpenRequest,
  type QueryOptions,
  type QueryRequest,
  type ReadOptions,
} from "../../src/read/index.ts";

/**
 * Explicit local-user authority fixture for unit tests that exercise receipt loading/querying.
 * Production callers must obtain host authority independently instead of hard-coding this.
 */
export const LOCAL_USER_AUTHORITY: ReadAuthority = {
  selection: { kind: "named", id: "local-user", version: "1.0.0" },
  host: { kind: "established", allowBuiltinDiscovery: true },
  sources: { builtinDiscovery: true },
};

export const loadReceipts = (opts: LoadOptions = {}) =>
  realLoadReceipts({ authority: LOCAL_USER_AUTHORITY, ...opts });

const fileAuthority = (file: string): ReadAuthority => ({
  ...LOCAL_USER_AUTHORITY,
  sources: { ...LOCAL_USER_AUTHORITY.sources, explicitSources: [resolve(file)] },
});

export const readReceiptFile = (file: string, opts: ReadOptions = {}) =>
  realReadReceiptFile(file, { authority: fileAuthority(file), ...opts });

export const readHistorySegment = (file: string, opts: ReadOptions = {}) =>
  realReadHistorySegment(file, { authority: fileAuthority(file), ...opts });

export const queryReceipts = (req: QueryRequest, opts: QueryOptions = {}) =>
  realQueryReceipts(req, { authority: LOCAL_USER_AUTHORITY, ...opts });

export const openRecords = (req: OpenRequest, opts: QueryOptions = {}) =>
  realOpenRecords(req, { authority: LOCAL_USER_AUTHORITY, ...opts });
