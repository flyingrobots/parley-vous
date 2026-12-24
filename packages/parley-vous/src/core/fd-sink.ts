import { writeSync } from "node:fs";
import type { Sink } from "../write/run.ts";

/**
 * A sink on a file descriptor that delivers the whole line: a partial write continues from where
 * it stopped, and EAGAIN (a full pipe on a descriptor the runtime left non-blocking) waits a
 * millisecond and tries again, which is what a blocking write would have done.
 */
export function fdSink(fd: number): Sink {
  const pause = new Int32Array(new SharedArrayBuffer(4));
  return {
    write(line) {
      const buf = Buffer.from(line, "utf8");
      let off = 0;
      while (off < buf.length) {
        try { off += writeSync(fd, buf, off, buf.length - off); }
        catch (e) { if ((e as NodeJS.ErrnoException).code === "EAGAIN") { Atomics.wait(pause, 0, 0, 1); continue; } throw e; }
      }
    },
  };
}
