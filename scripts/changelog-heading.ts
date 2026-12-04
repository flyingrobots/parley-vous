// What a package changelog's heading for a version says (flyingrobots/parley-vous#174).
//
// A package's version moves in the pull request that makes the change, before anyone decides the
// day it is released. Its changelog heading then says so, in the one pending form
// `## [X.Y.Z] — unreleased`; the day is written when the release is cut, `## [X.Y.Z] — YYYY-MM-DD`.
// A dated heading therefore means released, or at least tagged:
//
// - the changelog test (scripts/release.test.ts) accepts either form for the manifest's version,
//   refuses a pending heading for any other version, two headings for one version and any heading
//   in neither form;
// - the release workflow's sanity job and the release gate (scripts/release-gate.ts) refuse a tag
//   whose heading is not dated.
//
// A package's root-level changelog is not governed by this: its headings name the spec version and
// belong to the release-eligibility checker (scripts/release-check.ts).

/** The form of one heading. Anything after the version that is neither of the two is malformed. */
export type HeadingForm = "dated" | "pending" | "malformed";
/** What a changelog says of one version. */
export type HeadingState = "missing" | "duplicate" | HeadingForm;
export interface VersionHeading { version: string; form: HeadingForm; line: string }

const HEADING = /^## \[(\d+\.\d+\.\d+)\](.*)$/s;
const DATED = /^ — \d{4}-\d{2}-\d{2}$/;
/** A fence delimiter: up to three spaces, then three or more backticks or tildes, then the rest of the line. */
const FENCE = /^ {0,3}(`{3,}|~{3,})(.*)$/s;

/**
 * Every `## [X.Y.Z]` heading of a changelog, in order, with its form. `## [Unreleased]` is not one,
 * and neither is anything inside a fenced code block: an example of a heading is not a heading. A
 * fence closes at a line of the same character, at least as long, and one left open hides the rest.
 */
export function versionHeadings(log: string): VersionHeading[] {
  const out: VersionHeading[] = [];
  let fence: string | null = null;
  for (const line of log.split(/\r\n|\n|\r/)) {
    const f = FENCE.exec(line);
    if (fence === null) {
      // A backtick fence's info string holds no backtick; without that rule the line is ordinary text.
      if (f && !(f[1]![0] === "`" && f[2]!.includes("`"))) { fence = f[1]!; continue; }
    } else {
      // A closing delimiter is the same character, at least as long, and only spaces or tabs follow it.
      if (f && f[1]![0] === fence[0] && f[1]!.length >= fence.length && /^[ \t]*$/.test(f[2]!)) fence = null;
      continue;
    }
    const m = HEADING.exec(line);
    if (!m) continue;
    const rest = m[2] ?? "";
    const form: HeadingForm = DATED.test(rest) ? "dated" : rest === " — unreleased" ? "pending" : "malformed";
    out.push({ version: m[1] ?? "", form, line: m[0] });
  }
  return out;
}

/** What the changelog says of `version`: no heading, more than one, or the form of its one heading. */
export function headingState(log: string, version: string): HeadingState {
  const own = versionHeadings(log).filter((h) => h.version === version);
  if (own.length === 0) return "missing";
  if (own.length > 1) return "duplicate";
  return own[0]!.form;
}

/** The versions other than `version` that the changelog marks pending: a pending heading belongs to the manifest's version alone. */
export function stalePending(log: string, version: string): string[] {
  return versionHeadings(log).filter((h) => h.form === "pending" && h.version !== version).map((h) => h.version);
}

/** Why a manifest's version is not stated by its changelog, or null when it is: one heading, dated or pending, and no other pending one. */
export function whyUnstated(log: string, version: string): string | null {
  const state = headingState(log, version);
  if (state === "missing") return `the changelog has no heading for ${version}`;
  if (state === "duplicate") return `the changelog has more than one heading for ${version}`;
  if (state === "malformed") return `the changelog's heading for ${version} is neither dated ("## [${version}] — YYYY-MM-DD") nor pending ("## [${version}] — unreleased")`;
  const stale = stalePending(log, version);
  if (stale.length > 0) return `the changelog marks ${stale.join(", ")} pending, and only the manifest's version (${version}) may be`;
  return null;
}

/** Why a tag for `version` is refused on its changelog, or null when it may be cut: its one heading is dated. */
export function whyNotReleasable(log: string, version: string): string | null {
  const state = headingState(log, version);
  if (state === "dated") return null;
  if (state === "pending") return `the changelog's heading for ${version} is still pending ("## [${version}] — unreleased"): date it with the release day before a tag is cut`;
  if (state === "duplicate") return `the changelog has more than one heading for ${version}`;
  if (state === "malformed") return `the changelog's heading for ${version} is not dated ("## [${version}] — YYYY-MM-DD")`;
  return `the changelog has no dated heading "## [${version}] — YYYY-MM-DD" for the version being released`;
}
