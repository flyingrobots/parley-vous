// parley-vous: the writer (`parley-vous/write`) and the reader (`parley-vous/read`) in one import.
// Every name either subpath exports is exported here. Five values carry the same name on both and
// are one value each (`SCHEMAS`, `SCHEMA_SOURCE`, `MAX_EXACT_DIGITS`, `exactJson`, `exactText`), so
// the two star exports agree on them. Two types carry the same name on both: `SchemaRef`, one
// alias of the generated pair declared on each, and `Messages`, the generated message types
// (flyingrobots/parley-vous#120); the explicit exports below name the root's
// (flyingrobots/parley-vous#216).
export * from "./write/index.ts";
export * from "./read/index.ts";
export type { SchemaRef } from "./write/index.ts";
export type * as Messages from "./messages.generated.ts";
