import type { Ports } from "../src/core/ports.ts";

/** One native handle table per Wasm host. No capabilities if loading fails. */
export function directories(): Pick<Ports,
  "createsAnchored" | "openDir" | "openDirToRead" | "closeDir" | "createNewIn" |
  "removeIn" | "metadataIn" | "listDirIn" | "readIn" | "appendIn" | "readAtIn" |
  "renameIn" | "removeDirAllIn" | "supportsRenameIn" | "supportsRemoveDirAllIn"
> | undefined;
