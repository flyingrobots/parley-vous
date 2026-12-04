import resultType from "./interactive-result.json" with { type: "json" };
import { fstatSync, statSync, writeSync } from "node:fs";
import { once } from "node:events";
import assert from "node:assert/strict";
import { isatty } from "node:tty";
import { resolve } from "node:path";

const [mode, entry] = process.argv.slice(2);
if (entry === "parley-vous/write") {
  const installedEntry = new URL(import.meta.resolve(entry));
  if (!installedEntry.pathname.startsWith(new URL("./node_modules/parley-vous/", import.meta.url).pathname)) {
    throw new Error("Expected parley-vous/write to resolve inside the clean consumer");
  }
}
const { defineTool, main, mainInteractive } = await import(entry);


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

const argv = [spec.name, "display", "--token", token];
const baseOptions = { cwd: process.cwd(), logDirectory: resolve("logs") };
// Some runtimes lazily create process-owned standard stream handles on first console access.
void process.stdout;
void process.stderr;
const ttyDescriptors = () => Array.from({ length: 128 }, (_, fd) => fd).filter((fd) => isatty(fd));

async function runWithoutDisplay() {
  if (mode === "default") return main(spec, argv, () => {}, baseOptions);
  const before = ttyDescriptors();
  const savedLog = console.log;
  const savedError = console.error;
  const count = mode === "repeat" ? 8 : 1;
  for (let session = 0; session < count; session++) {
    let paths;
    let called = false;
    const status = await mainInteractive(
      spec, mode === "help" || mode === "schema" ? [...argv, `--${mode}`] : argv,
      async (_run, _args, tty) => {
        called = true;
        if (paths !== tty.paths) throw new Error("handler did not receive the published paths");
        tty.input.setRawMode(true);
        tty.input.on("data", () => {});
        tty.output.write("display-without-key\n");
        // Allow the demand-driven reader to wait for input before the session ends.
        await new Promise((done) => setTimeout(done, 25));
      },
      {
        ...baseOptions,
        onCapturePaths(published) {
          if (paths || !Object.isFrozen(published)) throw new Error("invalid capture notification");
          paths = published;
          for (const path of Object.values(paths)) {
            if (path !== null) assert.equal(statSync(path).size, 0, "capture already contains writer output");
          }
          console.log("path notification", token);
          console.error("capture ready", token);
          if (mode === "callback") throw new Error(token);
        },
        resolved() {
          if (!paths) throw new Error("capture paths missing before resolution");
          if (mode === "startup") throw new Error(token);
          return {};
        },
      },
    );
    assert.equal(console.log, savedLog);
    assert.equal(console.error, savedError);
    if (!paths || called !== (mode === "repeat")) throw new Error("unexpected callback or handler invocation");
    assert.deepEqual(ttyDescriptors(), before, "terminal descriptors changed");
    if (mode !== "repeat") {
      writeSync(1, `capture-paths ${JSON.stringify(paths)}\n`);
      return status;
    }
    if (status !== 0) return status;
  }
  return 0;
}

if (["repeat", "help", "schema", "startup", "callback", "default"].includes(mode)) {
  process.exitCode = await runWithoutDisplay();
} else {
  const before = ttyDescriptors();
  let terminal;
  const status = await mainInteractive(spec, argv, async (run, _args, tty) => {
    terminal = tty;
    if (tty.input.isRaw) throw new Error("raw input started before the application requested it");
    const { input, output, paths } = tty;
    assert.equal(output.columns, 80);
    assert.equal(output.rows, 24);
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
  }, baseOptions);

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
    assert.deepEqual(ttyDescriptors(), before);
    assert.equal(terminal.input.destroyed, true);
    assert.throws(() => terminal.output.write("closed"), /terminal display is closed/);
    for (const [stream, fd] of [["stdout", 1], ["stderr", 2]]) {
      if (terminal.paths[stream] === null) writeSync(fd, `caller-owned ${stream} still writable\n`);
    }
  }
  process.exitCode = status;
}
