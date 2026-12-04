// What a package changelog's heading for a version says (a stub: nothing is recognised yet).
export type HeadingForm = "dated" | "pending" | "malformed";
export type HeadingState = "missing" | "duplicate" | HeadingForm;
export interface VersionHeading { version: string; form: HeadingForm; line: string }

export function versionHeadings(_log: string): VersionHeading[] { return []; }
export function headingState(_log: string, _version: string): HeadingState { return "missing"; }
export function stalePending(_log: string, _version: string): string[] { return []; }
/** Why a manifest's version is not stated by its changelog, or null when it is (dated or pending). */
export function whyUnstated(_log: string, _version: string): string | null { return "stub"; }
/** Why a tag for this version is refused on its changelog, or null when it may be cut. */
export function whyNotReleasable(_log: string, _version: string): string | null { return "stub"; }
