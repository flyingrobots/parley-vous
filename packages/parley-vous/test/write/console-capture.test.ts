import { describe, expect, test } from "bun:test";
import { captureConsole } from "../../src/write/console-capture.ts";

describe("console capture run binding", () => {
  test("single-run bootstrap buffering, attach flush, and cleanup", () => {
    const originalLog = console.log;
    const originalError = console.error;
    const seen: string[] = [];
    const cap = captureConsole();

    try {
      cap.run(() => {
        console.log("bootstrap-1");
        console.error("bootstrap-2");
        expect(cap.drain()).toEqual([
          { method: "log", text: "bootstrap-1" },
          { method: "error", text: "bootstrap-2" },
        ]);

        console.log("pre-attach");
        cap.attach({
          ended: false,
          write: (method, text) => seen.push(`${method}:${text}`),
        });
        console.log("live");
      });
    } finally {
      cap.release();
    }

    expect(seen).toEqual(["log:pre-attach", "log:live"]);
    expect(console.log).toBe(originalLog);
    expect(console.error).toBe(originalError);
  });

  test("overlapping runs bind diagnostics only to their originating run", async () => {
    const originalLog = console.log;
    const run1Events: string[] = [];
    const run2Events: string[] = [];
    let release1!: () => void;
    let release2!: () => void;
    const gate1 = new Promise<void>((r) => { release1 = r; });
    const gate2 = new Promise<void>((r) => { release2 = r; });
    let run1Boot!: () => void;
    let run2Boot!: () => void;
    const boot1 = new Promise<void>((r) => { run1Boot = r; });
    const boot2 = new Promise<void>((r) => { run2Boot = r; });

    const cap1 = captureConsole();
    const cap2 = captureConsole();

    const p1 = cap1.run(async () => {
      try {
        console.log("run1-boot-secret-alpha");
        run1Boot();
        await gate1;
        cap1.attach({
          ended: false,
          write: (method, text) => run1Events.push(`${method}:${text}`),
        });
        console.log("run1-live-alpha");
        await new Promise((r) => setTimeout(r, 10));
        console.error("run1-after-timer-alpha");
        return cap1.drain();
      } finally {
        cap1.release();
      }
    });

    const p2 = cap2.run(async () => {
      try {
        await boot1;
        console.log("run2-boot-secret-beta");
        run2Boot();
        await gate2;
        cap2.attach({
          ended: false,
          write: (method, text) => run2Events.push(`${method}:${text}`),
        });
        console.warn("run2-live-beta");
        await new Promise((r) => setTimeout(r, 5));
        console.log("run2-after-timer-beta");
        return cap2.drain();
      } finally {
        cap2.release();
      }
    });

    await Promise.all([boot1, boot2]);
    // Release run 1 first while run 2 is still running its handler.
    release1();
    release2();
    const [drain1, drain2] = await Promise.all([p1, p2]);

    expect(drain1).toEqual([]);
    expect(drain2).toEqual([]);
    expect(run1Events).toEqual([
      "log:run1-boot-secret-alpha",
      "log:run1-live-alpha",
      "error:run1-after-timer-alpha",
    ]);
    expect(run2Events).toEqual([
      "log:run2-boot-secret-beta",
      "warn:run2-live-beta",
      "log:run2-after-timer-beta",
    ]);
    expect(console.log).toBe(originalLog);
  });

  test("early release keeps wrapper active until last run ends and drops late output from released run", async () => {
    const originalLog = console.log;
    const run1Events: string[] = [];
    const run2Events: string[] = [];
    const cap1 = captureConsole();
    const cap2 = captureConsole();

    cap1.attach({ ended: false, write: (m, t) => run1Events.push(`${m}:${t}`) });
    cap2.attach({ ended: false, write: (m, t) => run2Events.push(`${m}:${t}`) });

    let lateFromRun1!: () => void;
    cap1.run(() => {
      console.log("r1-before-release");
      lateFromRun1 = () => console.log("r1-after-release");
      cap1.release();
      lateFromRun1();
    });

    expect(console.log).not.toBe(originalLog);

    cap2.run(() => {
      console.log("r2-still-active");
    });

    cap2.release();
    expect(console.log).toBe(originalLog);
    expect(run1Events).toEqual(["log:r1-before-release"]);
    expect(run2Events).toEqual(["log:r2-still-active"]);
  });

  test("nested run keeps parent and child output bound independently", () => {
    const originalLog = console.log;
    const parentEvents: string[] = [];
    const childEvents: string[] = [];
    const parent = captureConsole();
    const child = captureConsole();

    parent.attach({ ended: false, write: (m, t) => parentEvents.push(`${m}:${t}`) });
    child.attach({ ended: false, write: (m, t) => childEvents.push(`${m}:${t}`) });

    try {
      parent.run(() => {
        console.log("parent-before");
        try {
          child.run(() => {
            console.log("child-inside");
          });
        } finally {
          child.release();
        }
        console.log("parent-after");
      });
    } finally {
      parent.release();
    }

    expect(parentEvents).toEqual(["log:parent-before", "log:parent-after"]);
    expect(childEvents).toEqual(["log:child-inside"]);
    expect(console.log).toBe(originalLog);
  });

  test("console output outside any run is forwarded to the original console and not attributed to an active run", () => {
    const originalLog = console.log;
    const forwarded: unknown[][] = [];
    const seen: string[] = [];
    console.log = (...args: unknown[]) => { forwarded.push(args); };
    const cap = captureConsole();
    cap.attach({ ended: false, write: (m, t) => seen.push(`${m}:${t}`) });
    try {
      console.log("outside-run");
      expect(seen).toEqual([]);
      expect(forwarded).toEqual([["outside-run"]]);
    } finally {
      cap.release();
      console.log = originalLog;
    }
    expect(console.log).toBe(originalLog);
  });
});
