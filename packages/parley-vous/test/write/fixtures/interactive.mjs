import resultType from "./interactive-result.json" with { type: "json" };
import { fstatSync, statSync, writeSync } from "node:fs";
import { once } from "node:events";
import { resolve } from "node:path";

const [mode, entry] = process.argv.slice(2);
if (entry === "parley-vous/write") {
  const installedEntry = new URL(import.meta.resolve(entry));
  if (!installedEntry.pathname.startsWith(new URL("./node_modules/parley-vous/", import.meta.url).pathname)) {
    throw new Error("Expected parley-vous/write to resolve inside the clean consumer");
  }
}
const { defineTool, mainInteractive } = await import(entry);


const token = "private-fixture-value";
const spec = defineTool({
  name: "interactive-fixture",
  version: "1.0.0",
  retention: { count: 5 },
  commands: {
    display: {
      intent: "Exercise interactive writer routing",
      effects: { reads: [], writes: [], network: false, idempotent: true },
      secrets: ["--token"],
      emits: [resultType],
    },
  },
});

let terminal;
const status = await mainInteractive(spec, [spec.name, "display", "--token", token], async (run, _args, tty) => {
  terminal = tty;
  if (tty.input.isRaw) throw new Error("raw input started before the application requested it");
  const { input, output, paths } = tty;
  const abort = new AbortController();
  const interrupt = () => abort.abort();
  process.once("SIGINT", interrupt);
  try {
    input.setRawMode(true);
    const options = { signal: abort.signal };
    const key = once(input, "data", options);
    const resize = once(output, "resize", options);
    output.write(`display-ready ${JSON.stringify(paths)}\n`);
    const [[bytes]] = await Promise.all([key, resize]);
    output.write(`display-input ${bytes.toString()} ${output.columns}x${output.rows}\n`);
    run.step("rendered frame", "the terminal accepted a key and resized");
    run.result({ event: "result", message: token }, resultType);
    run.warning({ code: "fixture.warning", problem: token, remedy: "continue" });
    if (mode === "failure") throw new Error(token);
  } finally {
    process.off("SIGINT", interrupt);
  }
  // The application controls when raw input starts. Session disposal must restore the terminal.
}, { cwd: process.cwd(), logDirectory: resolve("logs") });

if (terminal) {
  for (const path of Object.values(terminal.paths)) {
    if (path === null) continue;
    const capture = statSync(path);
    // Children start with a small descriptor table. Compare identities to catch leaked sink FDs.
    for (let fd = 3; fd < 128; fd++) {
      let open;
      try { open = fstatSync(fd); } catch (error) {
        if (error.code !== "EBADF") throw error;
      }
      if (open?.dev === capture.dev && open.ino === capture.ino) throw new Error(`capture still open: ${path}`);
    }
  }
  if (!terminal.input.destroyed || !terminal.output.destroyed) throw new Error("owned terminal streams still open");
  for (const [stream, fd] of [["stdout", 1], ["stderr", 2]]) {
    if (terminal.paths[stream] === null) writeSync(fd, `caller-owned ${stream} still writable\n`);
  }
}
process.exitCode = status;
