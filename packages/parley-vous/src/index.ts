// parley-vous: the writer (`parley-vous/write`) and the reader (`parley-vous/read`) in one import.
// Every name either subpath exports is exported here. Five values carry the same name on both and
// are one value each (`SCHEMAS`, `SCHEMA_SOURCE`, `MAX_EXACT_DIGITS`, `exactJson`, `exactText`), so
// the two star exports agree on them. One type carries the same name as two declarations of one
// shape, `SchemaRef`; the explicit export below makes the root's the writer's
// (flyingrobots/parley-vous#216).
export * from "./write/index.ts";
export * from "./read/index.ts";
export type { SchemaRef } from "./write/index.ts";
