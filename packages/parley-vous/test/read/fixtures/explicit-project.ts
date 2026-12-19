// Harness for the explicit-project fixture suite (flyingrobots/parley-vous#630).
// It copies the hand-written files under runner/fixtures/explicit-project/ into an RFC 0002
// project directory and leaves the native worktree's .parley-vous/ untouched.

import { copyFileSync, mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

/** RFC 0002 §6 project key: SHA-256 hex, never a displayed name. */
export const PROJECT_KEY = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
/** Golden runner run. */
export const RUN = "01MA6E00000000000000000001";
/** UTC day of the fixture history segments. */
export const HISTORY_DAY = "2026-12-18";

const FIXTURES = resolve(import.meta.dir, "../../../../../runner/fixtures/explicit-project");

export interface ExplicitProjectWorld {
  readonly root: string;
  readonly nativeDir: string;
  readonly stateDir: string;
  readonly projectDir: string;
  readonly receiptPath: string;
  readonly historyPath: string;
  readonly env: Record<string, string>;
}

/** Scratch directories for one case: native worktree, state base, empty project tree. */
export function emptyWorld(): ExplicitProjectWorld {
  const root = mkdtempSync(join(realpathSync(tmpdir()), "parley-explicit-project-"));
  const nativeDir = join(root, "native");
  const stateDir = join(root, "state");
  const projectDir = join(stateDir, "parley-vous", "projects", PROJECT_KEY);
  mkdirSync(nativeDir, { recursive: true });
  mkdirSync(join(projectDir, "receipts"), { recursive: true });
  mkdirSync(join(projectDir, "history"), { recursive: true });
  return {
    root,
    nativeDir,
    stateDir,
    projectDir,
    receiptPath: join(projectDir, "receipts", `${RUN}.jsonl`),
    historyPath: join(projectDir, "history", `${HISTORY_DAY}.jsonl`),
    env: { XDG_STATE_HOME: stateDir },
  };
}

function copyFixture(name: string, destination: string): void {
  copyFileSync(join(FIXTURES, name), destination);
}

/** Materialise the golden explicit-project receipt. */
export function writeGoldenReceipt(world: ExplicitProjectWorld): void {
  copyFixture("golden.jsonl", world.receiptPath);
}

/** Materialise a project receipt that also carries protocol error and warning records. */
export function writeMixedReceipt(world: ExplicitProjectWorld): void {
  copyFixture("mixed.jsonl", world.receiptPath);
}

/** Materialise project history used by the defect cases. The previous UTC day is left absent. */
export function writeHistoryFixtures(world: ExplicitProjectWorld): void {
  copyFixture("history.jsonl", world.historyPath);
  copyFixture("truncated.jsonl", join(world.projectDir, "history", `truncated-${HISTORY_DAY}.jsonl`));
  copyFixture("conflict.jsonl", join(world.projectDir, "history", `conflict-${HISTORY_DAY}.jsonl`));
}
