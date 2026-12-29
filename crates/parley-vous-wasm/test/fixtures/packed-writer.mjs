// Runs from the extracted npm artifact, with no workspace module imports.
import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync } from "node:fs";
import { canonical, computeInv, defineTool, main, ParleyRedactionConflict, refuse, Run } from "./package/dist/write.js";
import { readReceiptFile } from "./package/src/read/index.ts";
import { conductCoreWriter, invokeWriterHook } from "./package/src/core/writer-session.ts";
const declaration = defineTool({
  name: "demo", version: "1", retention: { count: 10 },
  commands: { go: { intent: "run", effects: { reads: [], writes: [], network: false, idempotent: true }, emits: [] } },
});
const stdout = [], stderr = [], rendered = [];
const options = { cwd: process.cwd(), env: {}, stdout: { write: s => stdout.push(s) }, stderr: { write: s => stderr.push(s) } };
let structuredRun;
const status = await conductCoreWriter(declaration, { argv: ["go"], inputs: [{path:"-",role:"stdin"}] }, options, async run => {
  structuredRun = { id: run.id, path: run.receiptPath, dir: run.receiptDir };
  console.log("captured", { bad: Infinity });
  run.input("-", "late bytes");
  await Promise.resolve();
  throw new Error("handler broke");
});
assert.equal(status, 2);
const out = stdout.join("").trim().split("\n").map(s => JSON.parse(s));
assert.equal(out.filter(line => line.event === "run").length, 1);
assert.equal(out.filter(line => line.event === "end").length, 1);
assert.deepEqual(structuredRun, { id: out[0].run, path: out[0].paths.receipt, dir: dirname(out[0].paths.receipt) });
const receipt = readFileSync(out[0].paths.receipt, "utf8").trim().split("\n").map(s => JSON.parse(s));
assert(receipt.some(r => r.detail?.text === 'captured {"bad":null}'));
assert(receipt.some(r => r.detail?.stack?.includes("handler broke")));
assert(receipt.some(r => r.inputs?.some(i => i.sha256)));
assert.equal(stderr.join("").includes("uncaught.exception"), true);
assert.equal(stderr.join("").includes('"stack"'), false);
let humanReceipt, humanRun;
const human = await conductCoreWriter({
  ...declaration, human: line => {
    rendered.push(line.event);
    if (line.event === "warning") console.log("renderer diagnostic");
    if (line.event === "end") humanReceipt = line.receipt;
    return "rendered";
  },
}, { argv: ["go", "--human"] }, options, run => {
  humanRun = { id: run.id, path: run.receiptPath, dir: run.receiptDir };
  run.warning({ code: "tool.warning", problem: "visible" });
});
assert.equal(human, 0);
assert(rendered.includes("warning"));
const humanHead = JSON.parse(readFileSync(humanReceipt, "utf8").split("\n")[0]);
assert.deepEqual(humanRun, { id: humanHead.run, path: humanReceipt, dir: dirname(humanReceipt) });
assert(readFileSync(humanReceipt, "utf8").includes("renderer diagnostic"));
assert(stdout.join("").includes("rendered") || stderr.join("").includes("rendered"));
const history = process.cwd() + "/history";
const managedHistory = process.cwd() + "/managed-history";
const projected = [];
const statusWithHistory = await conductCoreWriter(declaration, { argv: ["go"] },
  { ...options, env: { PARLEY_VOUS_HISTORY: managedHistory } },
  run => { run.step("decision", "reason"); },
  { name: "fixture", transform(record) {
    projected.push(record.event);
    return record.event === "receipt.step" ? null : record;
  } });
assert.equal(statusWithHistory, 0);
assert(projected.includes("receipt.head"));
assert(projected.includes("receipt.step"));
assert(projected.includes("end"));
const [managedSegment, ...otherSegments] = readdirSync(managedHistory);
assert(managedSegment);
assert.deepEqual(otherSegments, []);
const managedEvents = readFileSync(join(managedHistory, managedSegment), "utf8").trimEnd()
  .split("\n").map(line => JSON.parse(line).event);
assert(managedEvents.includes("receipt.head"));
assert(managedEvents.includes("end"));
assert(!managedEvents.includes("receipt.step"));
assert.equal(existsSync(history), false);

// A caller can own the destination while the writer owns every byte that reaches it.
for (const engine of ["public", "core"]) {
  const lines = [];
  let closes = 0, receiptPath;
  const sink = { dir: "/external", path: "/external/log", append(line) { lines.push(line); }, close() { closes++; } };
  const opts = { ...options, env: { PARLEY_VOUS_HISTORY: history }, history: sink };
  const handle = run => { receiptPath = run.receiptPath; run.step("transport", "keep the exact bytes"); };
  const code = engine === "public"
    ? await main(declaration, ["demo", "go"], handle, opts)
    : await conductCoreWriter(declaration, { argv: ["go"] }, opts, handle);
  assert.equal(code, 0);
  assert.equal(closes, 1);
  assert(lines.every(line => line.endsWith("\n") && !line.slice(0, -1).includes("\n")));
  assert.equal(lines.join(""), readFileSync(receiptPath, "utf8"));
  assert.equal(existsSync(history), false);
}
// A failed append disables only history. Close errors cannot replace the run's own status.
{
  let attempts = 0, closes = 0, receiptPath;
  const sink = {dir: "/external", path: "/external/log",
    append() { attempts++; throw new Error("append failed"); },
    close() { closes++; throw new Error("close failed"); }};
  const code = await conductCoreWriter(declaration, {argv: ["go"]}, {...options, history: sink},
    run => { receiptPath = run.receiptPath; run.step("still running", "the receipt is authoritative"); });
  assert.equal(code, 0);
  assert.equal(attempts, 1);
  assert.equal(closes, 1);
  const records = readFileSync(receiptPath, "utf8").trimEnd().split("\n").map(line => JSON.parse(line));
  assert.equal(records.filter(r => r.code === "history.write_failed").length, 1);
  assert.equal(records.at(-1).status, 0);
}
{
  let closes = 0;
  const sink = {dir: "/external", path: "/external/log", append() { assert.fail("unstarted run appended"); }, close() { closes++; }};
  const code = await conductCoreWriter(declaration, {argv: ["go"]},
    {...options, history: sink, resolved() { throw new Error("bad arguments"); }},
    () => assert.fail("invalid arguments reached handler"));
  assert.equal(code, 3);
  assert.equal(closes, 1);
}
{
  const lines = [];
  const sink = {dir: "/external", path: "/external/log", append(line) { lines.push(JSON.parse(line)); }, close() {}};
  const code = await conductCoreWriter(declaration, {argv: ["go"]},
    {...options, history: {sink, name: "skip-steps", transform: r => r.event === "receipt.step" ? null : r}},
    run => run.step("private step", "withhold the stream copy"));
  assert.equal(code, 0);
  assert.equal(lines[0].event, "history.transform");
  assert(lines.some(line => line.event === "end"));
  assert(!lines.some(line => line.event === "receipt.step"));
}
{
  const beforeStderr = stderr.length;
  assert.equal(await conductCoreWriter(declaration, {argv: ["go"]},
    {...options, env: {PARLEY_VOUS_HISTORY: history}, history: null}, () => {}), 0);
  assert(!stderr.slice(beforeStderr).some(line => line.includes("history.unavailable")));
  assert.equal(existsSync(history), false);
}

// A diagnostic trace has writer-owned field names but contains untrusted text.
for (const secret of ["detail", "stack", "trace-private-token"]) {
  const command = {...declaration.commands.go, secrets: ["--token"]};
  const tool = {...declaration, commands: {go: command}};
  const diagnostics = [];
  let path;
  const fail = run => {
    path = run.receiptPath;
    const failure = new Error("handler failed");
    failure.stack = "trace " + secret;
    throw failure;
  };
  assert.equal(await main(tool, ["demo", "go", "--token", secret], fail,
    {...options, history: null, stderr: {write: s => diagnostics.push(JSON.parse(s))}}), 2);
  const records = readFileSync(path, "utf8").trimEnd().split("\n").map(s => JSON.parse(s));
  assert.deepEqual(records.find(r => r.event === "error").detail, {stack: "trace [redacted]"});
  assert.equal(diagnostics.find(r => r.event === "error").detail, undefined);
}

{
  const resolved = {number: 1e21, fraction: 1e-7};
  const preimage = {tool: "demo", v: "1", command: "go", inputs: [], resolved};
  const bytes = '{"command":"go","inputs":[],"resolved":{"fraction":1e-7,"number":1000000000000000000000},"tool":"demo","v":"1"}';
  assert.equal(canonical(preimage), bytes);
  const digest = createHash("sha256").update(bytes).digest("hex");
  assert.equal(computeInv(preimage), digest);
  let path;
  assert.equal(await main(declaration, ["demo","go"], run => { path = run.receiptPath; },
    {...options, history:null, resolved: () => resolved}), 0);
  assert.equal(JSON.parse(readFileSync(path,"utf8").split("\n")[0]).inv, digest);
}

// A projection whose JavaScript value has no JSON number must never become a valid null.
for (const [value, reason] of [[NaN,"not finite"], [Infinity,"not finite"], [10n**4096n,"more than 4096 digits"]]) {
  const pair = {id:"demo.open",version:"1.0.0"};
  const command = {...declaration.commands.go, emits:[{...pair,schema:{type:"object"}}]};
  const errors = [], historyLines = [];
  const sink = {dir:"/external",path:"/external/log",append:s=>historyLines.push(s),close(){}};
  const transform = record => record.event === "result" ? {...record,value} : record;
  assert.equal(await main({...declaration,commands:{go:command}}, ["demo","go"],
    run => run.result({event:"result",value:1},pair),
    {...options,history:{sink,transform},stderr:{write:s=>errors.push(JSON.parse(s))}}),0);
  assert.deepEqual(errors.map(e=>e.code),["history.transform_invalid"]);
  assert.ok(errors[0].problem.includes(reason));
  assert.ok(!historyLines.some(line=>line.includes('"event":"result"')));
}

// Reordering two original members can create a new secret in the projected bytes.
for (const [secret, payload, change, withheld] of [
  ['x","b":"y',{b:"y",note:"x"},({b,note,...rest})=>({...rest,note,b}),true],
  ['none-of-these',{b:"y",note:"x"},({b,note,...rest})=>({...rest,note,b}),false],
  ['x","b":"y',{b:"y",note:"x"},r=>r,false],
  ['},"1":"x',{note:"n"},r=>({...r,1:"x"}),true],
]) {
  const pair = {id:"demo.open",version:"1.0.0"};
  const command = {...declaration.commands.go, secrets:["--token"], emits:[{...pair,schema:{type:"object"}}]};
  const lines = [], errors = [];
  const sink = {dir:"/external",path:"/external/log",append:s=>lines.push(s),close(){}};
  const transform = r => r.event === "result" ? change(r) : r;
  assert.equal(await main({...declaration,commands:{go:command}},["demo","go","--token",secret],
    run=>run.result({event:"result",...payload},pair),
    {...options,history:{sink,transform},stderr:{write:s=>errors.push(JSON.parse(s).code)}}),0);
  assert.deepEqual(errors,withheld ? ["history.transform_unredacted"] : []);
  const projected = lines.find(line=>line.includes('"event":"result"'));
  assert.equal(projected === undefined,withheld);
  if (secret === "none-of-these") assert.ok(projected.includes('"note":"x","b":"y"'));
}

// The original spelling of a large bound can be lost when JavaScript loads a schema.
for (const [maximum, projected, warning] of [
  [18446744073709551615, 18446744073709551616n, "history.transform_uncheckable"],
  [18446744073709551615n, 18446744073709551616n, "history.transform_invalid"],
  [18446744073709551615n, 18446744073709551615n, null],
  [18446744073709551615, 7, null],
]) {
  const pair = { id: "demo.count", version: "1.0.0" };
  const command = {...declaration.commands.go, emits: [{...pair, schema: {
    type: "object", properties: {value: {type: "integer", maximum}},
  }}]};
  const lines = [], errors = [];
  const sink = {dir: "/external", path: "/external/log", append: line => lines.push(line), close() {}};
  const transform = record => record.event === "result" ? {...record, value: projected} : record;
  const code = await main({...declaration, commands: {go: command}}, ["demo", "go"],
    run => run.result({event: "result", value: 1}, pair),
    {...options, history: {sink, transform}, stderr: {write: line => errors.push(JSON.parse(line).code)}});
  assert.equal(code, 0);
  assert.deepEqual(errors, warning ? [warning] : []);
  assert.equal(lines.some(line => line.includes('"event":"result"')), warning === null);
}

// A host that cannot hold a directory open does not receive a live history callback.
const request = Buffer.from('{"contract":"history_v1","record":{"n":12345678901234567890}}');
const hook = transform => Buffer.from(invokeWriterHook(2, request, {history:{transform}})).toString();
assert.equal(hook(r => r), '{"contract":"history_v1","action":"project","record":{"n":12345678901234567890}}');
assert.deepEqual(JSON.parse(hook(() => refuse("tool.private", "keep private"))).diagnostic,
  { code: "tool.private", problem: "keep private" });
assert.equal(JSON.parse(hook(() => null)).action, "withhold");
assert.deepEqual(JSON.parse(hook(() => ({event:Infinity, t:NaN, seq:10n**4096n, value:1}))).record, {value:1});
assert.equal(JSON.parse(hook(() => { throw new Error("callback"); })).action, "failed");

// Host callbacks use the core's one selection for credentials, argument resolution and entry.
const activity = [];
const secret = "fixture-private-argument";
const declared = {
  ...declaration,
  commands: {
    other: { ...declaration.commands.go, secrets: ["other_source"] },
    go: { ...declaration.commands.go, secrets: ["first_source", "second_source", "--token"] },
  },
  sources: {
    other_source() { assert.fail("unselected credential resolver"); },
    async first_source() { activity.push("source 1"); console.log("source capture"); return true; },
    async second_source() { activity.push("source 2"); throw new Error("unavailable"); },
  },
};
const received = ["operand", "--token", secret, "--help", "--", "go"];
const inputText = "bytes captured at settlement";
writeFileSync("declared-input.txt", inputText);
writeFileSync("fallback-input.txt", inputText);
const resolvedOptions = {
  ...options,
  async resolved(args, command) {
    activity.push("resolved");
    assert.equal(command, "go"); assert.deepEqual(args, received);
    console.log("resolved capture");
    return { command, huge: 9007199254740993n };
  },
  async inputs(args, command) {
    activity.push("inputs");
    assert.equal(command, "go"); assert.deepEqual(args, received);
    return [{ path: "declared-input.txt", digestAtEnd: true }, { path: "fallback-input.txt" }];
  },
};
let resolverReceipt;
const invocation = { argv: ["--dry-run", "go", "operand", "--token", secret, "--", "--help", "--", "go"] };
assert.equal(await conductCoreWriter(declared, invocation, resolvedOptions, (run, args) => {
  activity.push("handler"); assert.deepEqual(args, received); resolverReceipt = run.receiptPath;
}), 0);
assert.deepEqual(activity, ["source 1", "source 2", "resolved", "inputs", "handler"]);
const savedText = readFileSync(resolverReceipt, "utf8");
assert.ok(savedText.includes('"huge":9007199254740993'));
assert.ok(!savedText.includes(secret));
const saved = savedText.trim().split("\n").map(JSON.parse);
assert.deepEqual(saved[0].redacted.sources, ["first_source"]);
const settled = saved.find(line => line.event === "receipt.inputs");
const digest = createHash("sha256").update(inputText).digest("hex");
for (const path of ["declared-input.txt", "fallback-input.txt"]) {
  assert.equal(settled.inputs.find(input => input.path === path).sha256, digest);
}
const warnings = saved.filter(line => line.code === "input.digested_at_end");
assert.equal(warnings.length, 1);
assert.match(warnings[0].problem, /fallback-input\.txt/);
assert.deepEqual(saved.filter(line => line.phase === "console" || line.detail?.method === "log")
  .map(line => line.detail?.text), ["source capture", "resolved capture"]);
activity.length = 0;
assert.equal(await conductCoreWriter(declared, { argv: ["--help", "go"] }, resolvedOptions,
  () => assert.fail("discovery entered handler")), 0);
assert.deepEqual(activity, ["source 1", "source 2"]);
const discovery = stdout.flatMap(line => line.trim().split("\n")).map(line => {
  try { return JSON.parse(line); } catch { return {}; }
}).filter(line => line.event === "run").at(-1);
assert.ok(readFileSync(discovery.paths.receipt, "utf8").includes("source capture"));
activity.length = 0;
const failureOffset = stderr.length;
assert.equal(await conductCoreWriter(declared, invocation, {
  ...resolvedOptions,
  resolved() { activity.push("resolved"); throw new Error("bad argument " + secret); },
}, () => assert.fail("invalid arguments entered handler")), 3);
assert.deepEqual(activity, ["source 1", "source 2", "resolved"]);
const failureText = stderr.slice(failureOffset).join("");
assert.equal(JSON.parse(failureText).code, "startup.arguments_invalid");
assert.ok(!failureText.includes(secret));
activity.length = 0;
assert.equal(await conductCoreWriter(declared, { argv: ["unrecognised"] }, resolvedOptions,
  () => assert.fail("unknown command entered handler")), 3);
assert.deepEqual(activity, []);

// A session which would reveal a secret is rejected before any tool-owned resolver runs.
for (const engine of ["public", "core"]) {
  activity.length = 0;
  const refusalAt = stderr.length;
  const session = "identity-" + secret;
  const mustNotEnter = () => assert.fail("invalid session reached the handler");
  const status = engine === "public"
    ? await main(declared, ["demo", ...invocation.argv], mustNotEnter, { ...resolvedOptions, session })
    : await conductCoreWriter(declared, { ...invocation, session }, resolvedOptions, mustNotEnter);
  assert.equal(status, 3);
  assert.deepEqual(activity, [], engine + " resolved inputs before rejecting the session");
  const text = stderr.slice(refusalAt).join("");
  assert.equal(JSON.parse(text).code, "startup.secret_in_identity");
  assert.ok(!text.includes(secret));
}

// A startup sink failure skips the handler and closes the run with status 4.
let startupEntered = false;
const refusedOutput = { write() { throw new Error("unwritable stream"); } };
assert.equal(await conductCoreWriter(declaration, { argv: ["--dry-run", "go"], session: "writer-session" },
  { ...options, stdout: refusedOutput }, () => { startupEntered = true; }), 4);
assert.equal(startupEntered, false);

// Every public metadata getter reflects the same core run before and after its handle closes.
let failedRun, metadata;
assert.equal(await conductCoreWriter(declaration, { argv: ["--dry-run", "go"], session: "writer-session" },
  { ...options, stderr: refusedOutput }, run => {
    failedRun = run;
    run.warning({ code: "tool.warning", problem: "visible" });
    metadata = [run.tool, run.v, run.session, run.cwd, run.dryRun, run.sinkFailed, run.redactionRefused, run.withheldFromHistory];
  }), 4);
assert.deepEqual(metadata, [declaration.name, declaration.version, "writer-session", options.cwd, true, true, false, 0]);
assert.equal(failedRun.sinkFailed, true);
assert.equal(failedRun.redactionRefused, false);
assert.equal(failedRun.withheldFromHistory, 0);

// A catch handler sees the same scrubbed pointers and explanation as the emitted diagnostic.
{
  const pair = {id: "demo.count", version: "1.0.0"};
  const secretKey = "fixture/private~name";
  const command = {...declaration.commands.go, secrets: ["--token"],
    emits: [{...pair, schema: {type: "object", required: [secretKey]}}]};
  let caught;
  const diagnostics = [];
  assert.equal(await conductCoreWriter({...declaration, commands: {go: command}},
    {argv: ["go", "--token", secretKey]},
    {...options, history: null, stderr: {write: text => diagnostics.push(text)}},
    run => {try { run.result({event: "result", [secretKey]: 1}, pair); } catch (error) {caught = error;} }), 4);
  const diagnostic = diagnostics.join("").trim().split("\n").map(s => JSON.parse(s))
    .find(line => line.code === "redaction.schema_conflict");
  assert.ok(diagnostic);
  assert.deepEqual(caught.schema, diagnostic.detail.schema);
  assert.deepEqual(caught.pointers, diagnostic.detail.at);
  assert.equal(caught.message, diagnostic.problem + "; reported as " + diagnostic.code);
}

// A keyword supplied as a credential may appear in neither the exception nor its diagnostic.
{
  const pair = {id: "demo.unknown", version: "1.0.0"};
  const secretKey = "undisclosed/keyword~here";
  const command = {...declaration.commands.go, secrets: ["--token"],
    emits: [{...pair, schema: {type: "object", [secretKey]: true}}]};
  let caught;
  const diagnostics = [];
  assert.equal(await conductCoreWriter({...declaration, commands: {go: command}},
    {argv: ["go", "--token", secretKey]},
    {...options, history: null, stderr: {write: text => diagnostics.push(text)}},
    run => {try { run.result({event: "result", [secretKey]: 1}, pair); } catch (error) {caught = error;} }), 4);
  const diagnostic = diagnostics.join("").trim().split("\n").map(s => JSON.parse(s))
    .find(line => line.code === "redaction.schema_unchecked");
  assert.ok(diagnostic);
  assert.deepEqual(caught.schema, diagnostic.detail.schema);
  assert.deepEqual(caught.redacted, diagnostic.detail.redacted);
  assert.deepEqual(caught.pointers, []);
  assert.equal(caught.construct, null);
  assert.equal(caught.message, diagnostic.problem + "; reported as " + diagnostic.code);
  assert.ok(![caught.message, JSON.stringify(caught), diagnostics.join("")].join("").includes(secretKey));
}

// JavaScript may hand the package a document without a JSON representation.
{
  let reads = 0;
  const cycle = {}; cycle.self = cycle;
  const bad = {...declaration, commands: {go: {...declaration.commands.go, emits: [{
    id: "tool.cycle", version: "1.0.0", get schema() { reads++; console.warn("reading the schema"); return cycle; },
  }]}}};
  const emitted = [], diagnostics = [];
  const opts = {...options, history: null,
    stdout: {write: text => emitted.push(JSON.parse(text))},
    stderr: {write: text => diagnostics.push(JSON.parse(text))}};
  const notCalled = () => assert.fail("an unreadable document reached the handler");
  assert.equal(await main(bad, ["demo", "--schema"], notCalled, opts), 2);
  assert.equal(reads, 1);
  assert.equal(emitted[0].event, "run");
  assert.equal(emitted.at(-1).status, 2);
  assert.ok(readFileSync(emitted[0].paths.receipt, "utf8").includes("reading the schema"));
  assert.ok(diagnostics.some(line => line.code === "uncaught.exception"));
  assert.equal(await main(bad, ["demo", "go"], notCalled, opts), 3);
  assert.equal(reads, 2);
  assert.equal(diagnostics.at(-1).code, "startup.declaration_invalid");
  const invalid = {...bad, commands: {go: {...bad.commands.go, emits: [
    ...bad.commands.go.emits, {id: "tool.missing", version: "1.0.0"},
  ]}}};
  assert.equal(await main(invalid, ["demo", "--schema"], notCalled, opts), 3);
  assert.equal(diagnostics.at(-1).code, "startup.declaration_invalid");
}

// The writer's bundled diagnostic schema applies when a tool supplies its own error.
{
  const tool = {...declaration, commands: {go: {...declaration.commands.go, secrets: ["MY_TOKEN"]}}};
  const errors = [];
  let thrown;
  const status = await main(tool, ["demo", "go"], run => {
    try { run.error({code: "fetch.failed", problem: "the fetch failed", retryable: true}); }
    catch (error) { thrown = error; throw error; }
  }, {...options, env: {MY_TOKEN: "true"}, history: null, stderr: {write: text => errors.push(JSON.parse(text))}});
  assert.equal(status, 4);
  assert.deepEqual(errors.map(e => e.code), ["secret.short", "redaction.schema_conflict"]);
  assert.ok(thrown instanceof ParleyRedactionConflict);
  assert.deepEqual(thrown.schema, errors[1].detail.schema);
  assert.deepEqual(thrown.pointers, errors[1].detail.at);
  assert.deepEqual(errors[1].detail.redacted, ["/retryable"]);
}

// Discovery and the receipt name the same possible effects in either placement.
for (const fallback of [false, true]) {
  const cwd = mkdtempSync(join(process.cwd(), "scope-"));
  const repo = join(cwd, ".parley-vous/receipts");
  const ignore = join(cwd, ".parley-vous/.gitignore");
  if (fallback) {
    mkdirSync(dirname(ignore));
    writeFileSync(ignore, "!receipts/\n");
  }
  const state = join(cwd, "state");
  const lines = [];
  assert.equal(await main(declaration, ["demo", "--help"], () => assert.fail("discovery entered handler"),
    {...options, cwd, history: null, env: {XDG_STATE_HOME: state}, stdout: {write: text => lines.push(JSON.parse(text))}}), 0);
  const receipt = lines.find(l => l.event === "run").paths.receipt;
  const actual = dirname(receipt);
  assert.equal(actual.startsWith(state + "/"), fallback);
  const head = JSON.parse(readFileSync(receipt, "utf8").split("\n")[0]);
  const scopes = head.effects.bookkeeping;
  assert.deepEqual(lines.find(l => l.event === "command").effects.bookkeeping, scopes);
  const stateScope = scopes.find(entry => entry.op === "create" && entry.scope.startsWith(state + "/")).scope;
  assert.deepEqual(scopes, [
    {op:"create", scope:repo + "/"}, {op:"create", scope:ignore}, {op:"delete", scope:repo + "/"},
    {op:"create", scope:stateScope}, {op:"delete", scope:stateScope}, {op:"append", scope:actual + "/"},
  ]);
  assert.equal(existsSync(state), fallback);
}

// A caller can read a receipt as exact text. Nested objects keep their JavaScript order.
{
  const pair = {id: "tool.members", version: "1.0.0"};
  let receiptPath;
  const lines = [];
  const opts = {...options, history: null, stdout: {write: text => lines.push(text)},
    resolved: () => ({command: "go", limit: 18446744073709551615n, floor: -9007199254740993n})};
  assert.equal(await main(declaration, ["demo", "go"], run => {
    receiptPath = run.receiptPath;
    run.result({event: "result", zebra: [{next: 9007199254740993n, floor: 2n}], alpha: 1}, pair,
      {tail: {zebra: 9, alpha: 0}, detail: true});
  }, opts), 0);
  const receipt = readFileSync(receiptPath, "utf8");
  const emitted = '"zebra":[{"next":9007199254740993,"floor":2}],"alpha":1';
  assert.ok(lines.some(line => line.includes(emitted)), "result members lost caller order");
  assert.ok(receipt.includes(emitted + ',"tail":{"zebra":9,"alpha":0},"detail":true'));
  assert.ok(receipt.includes('"resolved":{"command":"go","limit":18446744073709551615,"floor":-9007199254740993}'));
}

// Observe calls into the actual extracted module. Every wrapped export delegates to Wasm.
const writerCalls = [];
const originalInstance = WebAssembly.Instance;
class ObservedInstance extends originalInstance {
  get exports() {
    const delegated = { ...super.exports };
    const prefix = "parley-vous:core/bridge#";
    for (const [name, fn] of Object.entries(delegated)) {
      if (name.startsWith(prefix) && typeof fn === "function") {
        delegated[name] = (...values) => { writerCalls.push(name.slice(prefix.length)); return fn(...values); };
      }
    }
    return delegated;
  }
}
try {
  WebAssembly.Instance = ObservedInstance;
  let publicRun;
  assert.equal(await main(declaration, ["demo", "go"], run => {
    publicRun = run;
    assert.throws(() => run.page(null, true), TypeError);
    assert.throws(() => run.warning({ code: "invalid", problem: "problem" }), TypeError);
    assert.throws(() => run.error({ code: "demo.error", problem: "" }), TypeError);
    for (const status of [256, -1, 1.5, NaN, 1n]) assert.throws(() => run.end(status), TypeError);
    assert.equal(run.ended, false);
    run.step("observed", "the handler ran");
  }, options), 0);
  assert.ok(publicRun instanceof Run);
  assert.equal(publicRun.status, 0);
} finally { WebAssembly.Instance = originalInstance; }
for (const operation of ["identify-start", "reserve-start", "complete-start", "emit", "end", "close"]) {
  assert.ok(writerCalls.includes(operation), "public main missed " + operation + ": " + writerCalls.join(", "));
}

// Send the first two reports (or the first end) to an unknown handle. The core returns a
// structured refusal and keeps the real session alive for the writer to report and close.
for (const fault of ["describe", "uncaught", "end"]) {
  const diagnostics = [];
  let failures = 0, receiptPath;
  class FaultedInstance extends originalInstance {
    get exports() {
      const exports = {...super.exports};
      const name = "parley-vous:core/bridge#" + fault;
      if (fault !== "describe") {
        const real = exports[name];
        assert.equal(typeof real, "function");
        exports[name] = (...args) => {
          if (failures < (fault === "end" ? 1 : 2)) {
            failures++;
            return real(0, ...args.slice(1));
          }
          return real(...args);
        };
      }
      return exports;
    }
  }
  try {
    WebAssembly.Instance = FaultedInstance;
    const status = await main(declaration, ["demo", "go"], run => {
      receiptPath = run.receiptPath;
      if (fault === "describe") throw {toString() { throw new Error("no description"); }};
      if (fault === "uncaught") throw new Error("handler failure");
    }, {...options, history: null, stderr: {write: text => diagnostics.push(JSON.parse(text))}});
    assert.equal(status, fault === "end" ? 2 : 4);
    assert.deepEqual(diagnostics.map(e => e.code), fault === "uncaught" ? [] : ["uncaught.writer_failure"]);
    const receipt = readFileSync(receiptPath, "utf8").trimEnd().split("\n").map(line => JSON.parse(line));
    assert.equal(receipt[0].event, "receipt.head");
    assert.equal(receipt.at(-1).status, status);
    assert.equal(failures, fault === "end" ? 1 : fault === "uncaught" ? 2 : 0);
  } finally { WebAssembly.Instance = originalInstance; }
}

// Round-trip the installed writer's large sidecar record through the installed reader.
{
  const cwd = mkdtempSync(join(process.cwd(), "large-record-"));
  const ids = Array.from({ length: 4000 }, (_, index) => 9007199254740993n + BigInt(index));
  const output = [];
  const errors = [];
  let receiptPath;
  const tool = defineTool({
    name: "large-record", version: "1", retention: { count: 10 },
    commands: { go: { intent: "Write a large record", effects: { reads: [], writes: [], network: false, idempotent: true },
      emits: [{ id: "t.large", version: "1.0.0" }] } },
  });
  const status = await main(tool, ["large-record", "go"], run => {
    receiptPath = run.receiptPath;
    run.result({ event: "result", value: 7 }, { id: "t.large", version: "1.0.0" }, { ids });
  }, { cwd, env: { XDG_STATE_HOME: join(cwd, "state") }, history: null,
    stdout: { write: line => output.push(JSON.parse(line)) }, stderr: { write: line => errors.push(line) } });
  assert.equal(status, 0);
  assert.deepEqual(errors, []);
  const streamed = output.find(line => line.event === "result");
  assert.equal(streamed.value, 7);
  assert.equal(Object.hasOwn(streamed, "ids"), false);
  const side = readFileSync(receiptPath, "utf8").trim().split("\n").map(line => JSON.parse(line)).find(record => record.event === "sidecar");
  assert.equal(side.source, streamed.seq);
  const stored = readFileSync(join(dirname(receiptPath), side.path));
  assert.equal(stored.length, side.bytes);
  assert.equal(createHash("sha256").update(stored).digest("hex"), side.sha256);
  const line = stored.toString("utf8");
  assert(Buffer.byteLength(line, "utf8") > 65_536);
  assert(line.includes(`"ids":[${ids.map(String).join(",")}]`));
  const evidence = readReceiptFile(receiptPath, {
    authority: {
      selection: { kind: "named", id: "local-user", version: "1.0.0" },
      host: { kind: "established", sources: [dirname(receiptPath)], allowBuiltinDiscovery: false },
      sources: { explicitSources: [dirname(receiptPath)], builtinDiscovery: false },
    },
  });
  assert.deepEqual(evidence.quarantined, []);
  assert.equal(evidence.bundles.length, 1);
  const [bundle] = evidence.bundles;
  assert.equal(bundle.terminated, true);
  assert.equal(bundle.sidecars.length, 1);
  assert.equal(bundle.reuse.unavailable, false);
  const restored = bundle.records.find(record => record.event === "result");
  assert.equal(restored.seq, streamed.seq);
  assert.deepEqual(restored.record.ids, ids);
}

let entered = false;
assert.equal(await conductCoreWriter(declaration, { argv: ["--help"] }, options, () => { entered = true; }), 0);
assert.equal(entered, false);
const before = [stdout.length, stderr.length];
writeFileSync("./package/core/parley-vous.wasm", Buffer.from("changed"));
await assert.rejects(conductCoreWriter(declaration, { argv: ["go"] }, options, () => { entered = true; }),
  { code: "bridge.core_digest_mismatch" });
assert.equal(entered, false);
assert.deepEqual([stdout.length, stderr.length], before);

// The public Node bundle also has to use the verified planner. Tampering must fail before
// any resolver, handler or output, even after another invocation has succeeded.
await assert.rejects(main(declaration, ["demo", "go"], () => { entered = true; }, options),
  { code: "bridge.core_digest_mismatch" });
assert.equal(entered, false);
assert.deepEqual([stdout.length, stderr.length], before);
