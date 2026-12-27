import { expect, test } from "bun:test";
import type { Bridge } from "../../src/core/bridge.ts";
import { CLOSE, OpenedRun } from "../../src/core/opened-run.ts";

const utf8 = new TextEncoder();

function jsonBytes(value: unknown): Uint8Array {
  return utf8.encode(JSON.stringify(value));
}

function makeControlledRun(onStreamWrite: (line: string, run: OpenedRun) => void) {
  const receipt: Array<Record<string, unknown>> = [];
  const calls: string[] = [];
  let seq = 0;
  let sinkFailed = false;
  let ended = false;
  let closed = false;
  let runRef!: OpenedRun;

  const bridge = {
    runState(_handle: number) {
      return jsonBytes({
        outcome: { code: "run.state" },
        sinkFailed,
        redactionRefused: false,
        withheldFromHistory: 0,
      });
    },
    emit(_handle: number, requestBytes: Uint8Array) {
      calls.push("emit");
      const request = JSON.parse(new TextDecoder().decode(requestBytes)) as {
        route: string;
        record: Record<string, unknown>;
      };
      seq += 1;
      const line = { ...request.record, seq };
      if (request.route === "stdout" || request.route === "stderr") {
        // Mirror core emit_event ordering: stream sink runs before the receipt copy is appended.
        try {
          onStreamWrite(JSON.stringify(line), runRef);
        } catch {
          sinkFailed = true;
        }
      }
      receipt.push(line);
      return jsonBytes({
        outcome: { code: "write.written" },
        line: { seq, text: JSON.stringify(line) },
      });
    },
    writerOperation(_handle: number, requestBytes: Uint8Array) {
      calls.push("writerOperation");
      const request = JSON.parse(new TextDecoder().decode(requestBytes)) as {
        operation: string;
        record?: Record<string, unknown>;
      };
      seq += 1;
      const line = { ...(request.record ?? { event: request.operation }), seq };
      try {
        onStreamWrite(JSON.stringify(line), runRef);
      } catch {
        sinkFailed = true;
      }
      receipt.push(line);
      return jsonBytes({
        outcome: { code: "write.written" },
        line: { seq, text: JSON.stringify(line) },
      });
    },
    end(_handle: number, requestedStatus: number) {
      calls.push(`end:${requestedStatus}`);
      if (ended) {
        return jsonBytes({ outcome: { code: "write.after_end" } });
      }
      ended = true;
      seq += 1;
      const status = sinkFailed ? 4 : requestedStatus;
      receipt.push({ event: "end", status, seq });
      return jsonBytes({
        outcome: { code: "run.ended" },
        status,
        line: JSON.stringify({ event: "end", status, seq }),
      });
    },
    close(_handle: number) {
      calls.push("close");
      if (!ended) {
        return jsonBytes({ outcome: { code: "bridge.run_open" } });
      }
      closed = true;
      return jsonBytes({ outcome: { code: "run.closed" } });
    },
  } as unknown as Bridge;

  runRef = new OpenedRun(bridge, {
    outcome: { code: "run.started" },
    run: 1,
    runId: "01M81NYC9E28S33150VJB8ZP7E",
    receiptPath: "/tmp/reentrant-test/receipt.jsonl",
  });

  return {
    run: runRef,
    receipt,
    calls,
    isClosed: () => closed,
  };
}

test("reentrant run.end during result emission is refused and preserves record before end (caught by sink)", () => {
  let caught: unknown;
  const { run, receipt, calls, isClosed } = makeControlledRun((_line, current) => {
    try {
      current.end(0);
    } catch (error) {
      caught = error;
    }
  });

  const seq = run.result({ event: "result", ok: true }, { id: "t.result", version: "1.0.0" });
  expect(seq).toBe(1);
  expect(caught).toBeInstanceOf(TypeError);
  expect((caught as Error).message).toMatch(/cannot end a run while another operation is in progress/i);
  expect(run.ended).toBe(false);
  expect(run.status).toBeNull();
  expect(calls).toEqual(["emit"]);

  const finalStatus = run.end(0);
  expect(finalStatus).toBe(0);
  expect(run.ended).toBe(true);
  expect(run.status).toBe(0);
  run[CLOSE]();
  expect(isClosed()).toBe(true);
  expect(receipt.map((entry) => entry.event)).toEqual(["result", "end"]);
  expect(receipt[1]?.status).toBe(0);
});

test("reentrant run.end during result emission that escapes the sink reports sink failure status 4", () => {
  const { run, receipt, calls } = makeControlledRun((_line, current) => {
    current.end(0);
  });

  const seq = run.result({ event: "result", ok: true }, { id: "t.result", version: "1.0.0" });
  expect(seq).toBe(1);
  expect(run.sinkFailed).toBe(true);
  expect(run.ended).toBe(false);
  expect(calls).toEqual(["emit"]);

  const finalStatus = run.end(0);
  expect(finalStatus).toBe(4);
  expect(run.ended).toBe(true);
  expect(run.status).toBe(4);
  run[CLOSE]();
  expect(receipt.map((entry) => entry.event)).toEqual(["result", "end"]);
  expect(receipt[1]?.status).toBe(4);
});

test("ordinary finalization through the same entry point keeps result before end", () => {
  const { run, receipt, calls, isClosed } = makeControlledRun(() => {});

  const seq = run.result({ event: "result", ok: true }, { id: "t.result", version: "1.0.0" });
  expect(seq).toBe(1);
  const finalStatus = run.end(0);
  expect(finalStatus).toBe(0);
  expect(run.ended).toBe(true);
  expect(run.status).toBe(0);
  run[CLOSE]();
  expect(isClosed()).toBe(true);
  expect(calls).toEqual(["emit", "end:0", "close"]);
  expect(receipt.map((entry) => entry.event)).toEqual(["result", "end"]);
});

test("reentrant run.end during writerOperation is refused before touching the bridge", () => {
  let caught: unknown;
  const { run, receipt, calls } = makeControlledRun((_line, current) => {
    try {
      current.end(0);
    } catch (error) {
      caught = error;
    }
  });

  run.writerStep("start", "testing reentrancy");
  expect(caught).toBeInstanceOf(TypeError);
  expect((caught as Error).message).toMatch(/cannot end a run while another operation is in progress/i);
  expect(calls).toEqual(["writerOperation"]);
  expect(run.end(0)).toBe(0);
  run[CLOSE]();
  expect(receipt.map((entry) => entry.event)).toEqual(["receipt.step", "end"]);
});
