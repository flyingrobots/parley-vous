// Adapt the caller's synchronous Validator to the two phases the core reader requests.
import type { ReaderPath, ReaderValidationReply, ReaderValidationRequest } from "../bridge.generated.ts";
import type { Validator } from "./contracts.ts";
import { exactText, parseExact } from "../write/exact.ts";
import { captureConsole } from "../write/console-capture.ts";
import { describeException } from "./callback-error.ts";

const utf8 = new TextEncoder();
const decoder = new TextDecoder();

function pathOf(path: ReaderPath): (number | string)[] {
  return path.steps.map(step => step.member ?? Number(step.index));
}

type RecordOrder = (record: Record<string, unknown>, file: string, line: number, digest?: string) => Record<string, unknown>;

export function validatorCallback(validator: Validator, recordOrder: RecordOrder, standalone?: (error: unknown) => void): (slot: number, request: Uint8Array) => Uint8Array {
  return (slot, request) => {
    const parsed = parseExact(decoder.decode(request));
    if (!parsed.ok || slot !== 1) return new Uint8Array();
    const { contract, source, places, record, file, line, sidecarSha256 } = parsed.value as ReaderValidationRequest;
    const capture = standalone ? undefined : captureConsole();
    const invoke = (): ReaderValidationReply | undefined => {
      try {
        if (contract === "validate_v1" && record && file && line !== undefined) {
          return { contract, validation: validator.validate(recordOrder(record, file, Number(line), sidecarSha256)) };
        } else if (contract === "integer_places_v1" && source !== undefined && places) {
          const parsedLine = parseExact(source);
          const object = parsedLine.ok ? parsedLine.value : parsedLine.partial;
          const selected = object && typeof object === "object" && !Array.isArray(object)
            ? validator.integerPlaces(object as Record<string, unknown>, places.map(pathOf)) : [];
          return { contract, places: selected.map(path => ({
            steps: path.map(part => typeof part === "string" ? { member: part } : { index: part }),
          })) };
        }
        return undefined;
      } catch (error) {
        standalone?.(error);
        if (contract === "integer_places_v1") {
          let problem: string;
          try { problem = error instanceof Error ? error.message : String(error); }
          catch { problem = "the thrown value could not be described"; }
          return { contract, problem };
        }
        return { contract, ...describeException(error) };
      } finally {
        capture?.release();
      }
    };
    const reply = capture ? capture.run(invoke) : invoke();
    if (reply === undefined) return new Uint8Array();
    const captured = (capture?.drain() ?? []).map(item => ({ contract: "console_v1" as const, ...item }));
    try {
      return utf8.encode(exactText(captured.length ? { ...reply, captured } : reply));
    } catch (error) {
      return utf8.encode(exactText({ contract, captured, ...describeException(error) }));
    }
  };
}
