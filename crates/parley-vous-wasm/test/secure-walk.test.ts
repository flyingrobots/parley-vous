// The secure-path walk of `node-host.ts` (flyingrobots/parley-vous#309), over a filesystem the
// test describes, so it can hold entries another user owns, which a test cannot make on a real
// one. The rule is `Filesystem::creates_anchored`'s: every directory the path is resolved through
// is this user's or root's and not writable by group or other, except a root-owned sticky
// directory, in which every entry passed through must be this user's (root's, for a link); a link
// is judged in the directory that holds it and then followed.

import { describe, expect, test } from "bun:test";
import { secureWalk, type PathEntry, type PathView } from "../../../packages/parley-vous/src/core/node-host.ts";

const ME = 501;
const THEM = 502;
const ROOT = 0;

type Node = PathEntry & { target?: string };

const dir = (uid: number, mode: number): Node => ({ uid, mode, kind: "directory" });
const link = (uid: number, target: string): Node => ({ uid, mode: 0o777, kind: "link", target });
const file = (uid: number): Node => ({ uid, mode: 0o644, kind: "other" });

/** A view of `tree`, recording every path it was asked about. */
function view(tree: Record<string, Node>): PathView & { asked: string[] } {
  const asked: string[] = [];
  return {
    user: ME,
    asked,
    lstat: (path) => {
      asked.push(path);
      const node = tree[path];
      return node === undefined ? null : { uid: node.uid, mode: node.mode, kind: node.kind };
    },
    readlink: (path) => new TextEncoder().encode(tree[path]?.target ?? ""),
  };
}

/** `/`, a root-owned sticky `/tmp`, and a directory of this user's in it. */
const BASE: Record<string, Node> = {
  "/": dir(ROOT, 0o755),
  "/tmp": dir(ROOT, 0o1777),
  "/tmp/mine": dir(ME, 0o700),
};

const refused = (path: string, followFinal: boolean, tree: Record<string, Node>): string => {
  try {
    secureWalk(path, followFinal, view(tree));
  } catch (error) {
    return error instanceof Error ? error.message : String(error);
  }
  return "passed";
};

describe("the secure-path walk", () => {
  test("a path through this user's directory in /tmp passes", () => {
    expect(refused("/tmp/mine/f", false, BASE)).toBe("passed");
  });

  test("a link another user owns in a sticky directory is refused, though it leads to this user's directory", () => {
    const tree = { ...BASE, "/tmp/theirs": link(THEM, "/tmp/mine") };
    expect(refused("/tmp/theirs/f", false, tree)).toBe("/tmp/theirs is in a shared directory and not this user's");
  });

  test("a link root or this user owns in a sticky directory is followed and its target checked", () => {
    for (const owner of [ROOT, ME]) {
      expect(refused("/tmp/ours/f", false, { ...BASE, "/tmp/ours": link(owner, "/tmp/mine") })).toBe("passed");
    }
  });

  test("a directory another user owns in a sticky directory is refused", () => {
    expect(refused("/tmp/d/f", false, { ...BASE, "/tmp/d": dir(THEM, 0o700) })).toBe("/tmp/d is in a shared directory and not this user's");
  });

  test("a final link another user owns in a sticky directory is refused when it would be followed", () => {
    const tree = { ...BASE, "/tmp/mine/target": file(ME), "/tmp/h": link(THEM, "/tmp/mine/target") };
    expect(refused("/tmp/h", true, tree)).toBe("/tmp/h is in a shared directory and not this user's");
  });

  test("a final link is not followed for a create, and is followed for an append into the directories it leads through", () => {
    const tree = {
      ...BASE,
      "/tmp/mine/shared": dir(ME, 0o777),
      "/tmp/mine/shared/target": file(ME),
      "/tmp/mine/h": link(ME, "shared/target"),
    };
    expect(refused("/tmp/mine/h", false, tree)).toBe("passed");
    expect(refused("/tmp/mine/h", true, tree)).toBe("/tmp/mine/shared is writable by group or other");
  });

  test("a directory others can write that a chain of links passes through is refused: safe/link -> shared/hop -> target", () => {
    const tree = {
      ...BASE,
      "/tmp/mine/safe": dir(ME, 0o700),
      "/tmp/mine/shared": dir(ME, 0o777),
      "/tmp/mine/target": dir(ME, 0o700),
      "/tmp/mine/safe/link": link(ME, "../shared/hop"),
      "/tmp/mine/shared/hop": link(ME, "../target"),
    };
    expect(refused("/tmp/mine/safe/link/f", false, tree)).toBe("/tmp/mine/shared is writable by group or other");
  });

  test("a relative link with .. is resolved from the directory that holds it", () => {
    const tree = {
      ...BASE,
      "/tmp/mine/a": dir(ME, 0o700),
      "/tmp/mine/open": dir(ME, 0o777),
      "/tmp/mine/a/up": link(ME, "../open"),
    };
    expect(refused("/tmp/mine/a/up/f", false, tree)).toBe("/tmp/mine/open is writable by group or other");
  });

  test("every link on the way is checked, a chain of them included", () => {
    const tree = {
      ...BASE,
      "/tmp/mine/one": link(ME, "/tmp/two"),
      "/tmp/two": link(THEM, "/tmp/mine"),
    };
    expect(refused("/tmp/mine/one/f", false, tree)).toBe("/tmp/two is in a shared directory and not this user's");
  });

  test("a loop of links is refused, not walked forever", () => {
    const tree = { ...BASE, "/tmp/mine/a": link(ME, "b"), "/tmp/mine/b": link(ME, "a") };
    expect(refused("/tmp/mine/a/f", false, tree)).toBe("/tmp/mine/a/f passes through more than 32 links");
  });

  test("a directory another user owns outside a sticky directory is refused", () => {
    expect(refused("/srv/f", false, { "/": dir(ROOT, 0o755), "/srv": dir(THEM, 0o755) })).toBe("/srv belongs to another user");
  });

  test("a link target that starts with U+FEFF is walked as written: the BOM is part of the name the open follows", () => {
    const tree = {
      ...BASE,
      "/tmp/mine/open": dir(ME, 0o700),
      "/tmp/mine/\uFEFFopen": dir(ME, 0o777),
      "/tmp/mine/l": link(ME, "\uFEFFopen"),
    };
    expect(refused("/tmp/mine/l/f", false, tree)).toBe("/tmp/mine/\uFEFFopen is writable by group or other");
  });

  test("a link that vanishes before it is read reports the filesystem's own error, not a decoding one", () => {
    const gone = Object.assign(new Error("ENOENT: no such file or directory, readlink"), { code: "ENOENT" });
    const v: PathView = {
      ...view({ ...BASE, "/tmp/mine/l": link(ME, "x") }),
      readlink: () => {
        throw gone;
      },
    };
    let thrown: unknown;
    try {
      secureWalk("/tmp/mine/l/f", false, v);
    } catch (error) {
      thrown = error;
    }
    expect(thrown).toBe(gone);
  });

  test("a missing final name passes, for an exclusive create to make", () => {
    for (const followFinal of [false, true]) expect(refused("/tmp/mine/new", followFinal, BASE)).toBe("passed");
  });

  test("a missing directory on the way is refused before anything is opened: another user could make it in between", () => {
    const v = view(BASE);
    expect(() => secureWalk("/tmp/none/f", false, v)).toThrow("/tmp/none does not exist");
    expect(v.asked).toEqual(["/", "/tmp", "/tmp/none"]);
    expect(refused("/tmp/mine/none/deeper/f", false, BASE)).toBe("/tmp/mine/none does not exist");
  });

  test("a missing directory on the way is the not-found the open would have reported", () => {
    let kind = "";
    try {
      secureWalk("/tmp/none/f", false, view(BASE));
    } catch (error) {
      kind = (error as { error?: { kind?: { tag?: string } } }).error?.kind?.tag ?? ""; // checked: read only to compare
    }
    expect(kind).toBe("not-found");
  });

  test("a dangling link on the way is refused, its target being a missing directory", () => {
    expect(refused("/tmp/mine/l/f", false, { ...BASE, "/tmp/mine/l": link(ME, "/tmp/mine/gone") })).toBe("/tmp/mine/gone does not exist");
  });

  test("a final directory component is checked for ownership and group/other writability", () => {
    expect(refused("/tmp/mine/open", true, { ...BASE, "/tmp/mine/open": dir(ME, 0o777) })).toBe("/tmp/mine/open is writable by group or other");
    expect(refused("/srv", true, { "/": dir(ROOT, 0o755), "/srv": dir(THEM, 0o755) })).toBe("/srv belongs to another user");
    expect(refused("/open", true, { "/": dir(ROOT, 0o755), "/open": dir(ME, 0o777) })).toBe("/open is writable by group or other");
  });
});
