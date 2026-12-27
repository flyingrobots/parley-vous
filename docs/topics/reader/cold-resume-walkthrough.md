# A reproducible cold-resume walkthrough

A small, self-contained demonstration of two example tools writing Parley-vous receipts and a fresh
reader reconstructing what happened from those receipts alone. Every JSONL line below is captured
directly from running the scenario with the core; none is hand-edited.

For the earlier case study on real `footprint` receipts, see
[A cold resume on real history](cold-resume.md).

## Run it from a clean checkout

```sh
bun run examples/cold-resume/run.ts
```

The script creates a fresh temporary directory, runs both example tools
([`examples/cold-resume/check-note.ts`](../../../examples/cold-resume/check-note.ts) and
[`examples/cold-resume/word-count.ts`](../../../examples/cold-resume/word-count.ts)), and then
runs a fresh reader (`queryReceipts` and `openRecords`) over the resulting receipts. Pass
`--json` to emit the full structured summary, including every captured line.

## Scenario

| # | Tool | Label | Run ID | Exit | `end` | `inv` | Key outcome |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `check-note` | `check-note-clean` | `01MAVPKTFVTX676N2ZA955NZR1` | `0` | yes | `19330f5df09e5b24a4922e5cc47bc45bebbb1f8331e0740adf885ea7abe52a4c` | Clean success |
| 2 | `check-note` | `check-note-warning` | `01MAVPKTJQY5YBDASCTM755NXR` | `0` | yes | `05ff1442a1d160c44d19b5cb436b0662e9ef6cd26709dd05a0897c7355ff64d6` | Success with warning `note.todo_present` |
| 3 | `check-note` | `check-note-empty-failure` | `01MAVPKTNJTZZ3WEDM1N2KZ67N` | `2` | yes | `959a956043ba57d439dd3bbf7c2a46baa2ce35483155afdd4db3eafcfd3dc2da` | Failed with `note.empty` |
| 4 | `word-count` | `word-count-interrupted` | `01MAVPKTRDP57H42PC8MXEARW0` | `137` | **no** | *(none)* | Interrupted before `end` (`no_end_in_window`) |
| 5 | `word-count` | `word-count-divergent-a` | `01MAVPKTV7TQA4XVFH2TRFJF21` | `0` | yes | `46e76bef814865967fb6f0bb28827f53d06177b0c6a4d8a6446e2df6d60a4c9a` | Succeeded with `words: 5` |
| 6 | `word-count` | `word-count-divergent-b` | `01MAVPKTY2DAVQ1SQBFW07CFK0` | `0` | yes | `46e76bef814865967fb6f0bb28827f53d06177b0c6a4d8a6446e2df6d60a4c9a` | Succeeded with `words: 6` |

Runs 5 and 6 form a **divergent pair**: identical `argv`, identical `resolved` arguments,
identical declared input bytes, and identical `inv`, yet different `words` results
(5 vs 6).

## Reads made and bytes returned

| Read | Kind | View | Budget | Bytes returned | Notes |
| --- | --- | --- | --- | --- | --- |
| 1 | `query` | `what-ran` | `{"records":50}` | 5747 | All 6 runs returned; `folded: 0`, `excluded: 0` |
| 2 | `query` | `what-failed` | `{"records":50}` | 6923 | Failure, warning, and undetermined run surfaced first; `folded: 0` |
| 3 | `open` | `what-failed` | `{"records":5}` | 3897 | Opened 5 of 5 supporting `(run, seq)` records |

## Captured supporting records

The warning, meaningful failure, interrupted step, and both divergent results as emitted by the
two tools:

```jsonl
{"event":"warning","t":1798373501531,"seq":3,"run":"01MAVPKTJQY5YBDASCTM755NXR","producer":{"tool":"check-note","v":"0.1.0","hostname":"Mac.hsd1.wa.comcast.net","pid":36421},"code":"note.todo_present","problem":"Note /var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/todo.md still contains a TODO marker","_schema":{"id":"parley-vous.warning","version":"1.0.0"}}
{"event":"error","t":1798373501622,"seq":3,"run":"01MAVPKTNJTZZ3WEDM1N2KZ67N","producer":{"tool":"check-note","v":"0.1.0","hostname":"Mac.hsd1.wa.comcast.net","pid":36422},"code":"note.empty","problem":"Note /var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/empty.md is empty","remedy":"Add content to the note before running check-note","_schema":{"id":"parley-vous.error","version":"1.0.0"}}
{"event":"receipt.step","t":1798373501712,"seq":2,"run":"01MAVPKTRDP57H42PC8MXEARW0","producer":{"tool":"word-count","v":"0.1.0","hostname":"Mac.hsd1.wa.comcast.net","pid":36423},"because":"this host cannot hold the receipt directory open, and retention deletes only beneath a directory it holds (§5.1)","decision":"retention: not performed","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
{"event":"result","t":1798373501803,"seq":5,"run":"01MAVPKTV7TQA4XVFH2TRFJF21","producer":{"tool":"word-count","v":"0.1.0","hostname":"Mac.hsd1.wa.comcast.net","pid":36424},"file":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/sample.txt","words":5,"_schema":{"id":"example.word_count","version":"1.0.0"}}
{"event":"result","t":1798373501895,"seq":5,"run":"01MAVPKTY2DAVQ1SQBFW07CFK0","producer":{"tool":"word-count","v":"0.1.0","hostname":"Mac.hsd1.wa.comcast.net","pid":36426},"file":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/sample.txt","words":6,"_schema":{"id":"example.word_count","version":"1.0.0"}}
```

## Captured reader query and digest (`what-ran`)

The `what-ran` read records its query and returns a `parley-vous.lens` digest listing all 6 runs
as separate sections. The divergent pair is **not folded** because the two runs emitted different
results (`words: 5` vs `words: 6`), and the interrupted run is
reported as `outcome: "undetermined"` with `reason: "no_end_in_window"`.

```jsonl
{"event":"query","t":1798373501975,"seq":3,"run":"01MAVPKV0JYV7798ZGYR9H4GHH","producer":{"tool":"parley-vous","v":"0.1.0","hostname":"unknown"},"asker":{"cwd":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT","task":"flyingrobots/parley-vous#139","tool":"cold-resume-walkthrough"},"budget":{"records":50},"note":"Establish what ran and which runs diverged","view":"what-ran","window":{"axis":"writer_t","from":1798373500439,"to":1798373502896},"_schema":{"id":"parley-vous.query","version":"1.0.0"},"authority":{"source":"named","policy":{"id":"local-user","version":"1.0.0"}}}
{"event":"lens","t":1798373501984,"seq":7,"run":"01MAVPKV0JYV7798ZGYR9H4GHH","producer":{"tool":"parley-vous","v":"0.1.0","hostname":"unknown"},"query":{"run":"01MAVPKV0JYV7798ZGYR9H4GHH","seq":3},"asker":{"tool":"cold-resume-walkthrough","cwd":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT","task":"flyingrobots/parley-vous#139"},"view":"what-ran","budget":{"records":50},"window":{"axis":"writer_t","from":1798373500439,"to":1798373502896},"loss":{"bound":"none_in_scope","excluded":0,"folded":0,"by":[]},"runs":[{"run":"01MAVPKTFVTX676N2ZA955NZR1","tool":"check-note","v":"0.1.0","argv":["check-note","/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/clean.md"],"resolved":{"command":"check","file":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/clean.md"},"inv":"19330f5df09e5b24a4922e5cc47bc45bebbb1f8331e0740adf885ea7abe52a4c","reported":{"terminal":"end"},"assessment":{"status":"succeeded"}},{"run":"01MAVPKTJQY5YBDASCTM755NXR","tool":"check-note","v":"0.1.0","argv":["check-note","/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/todo.md"],"resolved":{"command":"check","file":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/todo.md"},"inv":"05ff1442a1d160c44d19b5cb436b0662e9ef6cd26709dd05a0897c7355ff64d6","reported":{"terminal":"end"},"assessment":{"status":"succeeded"}},{"run":"01MAVPKTNJTZZ3WEDM1N2KZ67N","tool":"check-note","v":"0.1.0","argv":["check-note","/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/empty.md"],"resolved":{"command":"check","file":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/empty.md"},"inv":"959a956043ba57d439dd3bbf7c2a46baa2ce35483155afdd4db3eafcfd3dc2da","reported":{"terminal":"end"},"assessment":{"status":"failed"}},{"run":"01MAVPKTRDP57H42PC8MXEARW0","tool":"word-count","v":"0.1.0","argv":["word-count","/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/sample.txt","--interrupt"],"resolved":{"command":"count","file":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/sample.txt"},"reported":{"terminal":"none_in_window"},"assessment":{"status":"not_established","reason":"no_terminal_in_window"}},{"run":"01MAVPKTV7TQA4XVFH2TRFJF21","tool":"word-count","v":"0.1.0","argv":["word-count","/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/sample.txt"],"resolved":{"command":"count","file":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/sample.txt"},"inv":"46e76bef814865967fb6f0bb28827f53d06177b0c6a4d8a6446e2df6d60a4c9a","reported":{"terminal":"end"},"assessment":{"status":"succeeded"}},{"run":"01MAVPKTY2DAVQ1SQBFW07CFK0","tool":"word-count","v":"0.1.0","argv":["word-count","/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/sample.txt"],"resolved":{"command":"count","file":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT/sample.txt"},"inv":"46e76bef814865967fb6f0bb28827f53d06177b0c6a4d8a6446e2df6d60a4c9a","reported":{"terminal":"end"},"assessment":{"status":"succeeded"}}],"records":[{"run":"01MAVPKTFVTX676N2ZA955NZR1","seq":1,"event":"receipt.head","t":1798373501439},{"run":"01MAVPKTFVTX676N2ZA955NZR1","seq":5,"event":"end","t":1798373501441},{"run":"01MAVPKTJQY5YBDASCTM755NXR","seq":1,"event":"receipt.head","t":1798373501529},{"run":"01MAVPKTJQY5YBDASCTM755NXR","seq":6,"event":"end","t":1798373501532},{"run":"01MAVPKTNJTZZ3WEDM1N2KZ67N","seq":1,"event":"receipt.head","t":1798373501620},{"run":"01MAVPKTNJTZZ3WEDM1N2KZ67N","seq":5,"event":"end","t":1798373501622},{"run":"01MAVPKTRDP57H42PC8MXEARW0","seq":1,"event":"receipt.head","t":1798373501712},{"run":"01MAVPKTV7TQA4XVFH2TRFJF21","seq":1,"event":"receipt.head","t":1798373501801},{"run":"01MAVPKTV7TQA4XVFH2TRFJF21","seq":7,"event":"end","t":1798373501804},{"run":"01MAVPKTY2DAVQ1SQBFW07CFK0","seq":1,"event":"receipt.head","t":1798373501893},{"run":"01MAVPKTY2DAVQ1SQBFW07CFK0","seq":7,"event":"end","t":1798373501896},{"run":"01MAVPKTFVTX676N2ZA955NZR1","seq":2,"event":"receipt.step","t":1798373501439},{"run":"01MAVPKTFVTX676N2ZA955NZR1","seq":3,"event":"result","t":1798373501440},{"run":"01MAVPKTFVTX676N2ZA955NZR1","seq":4,"event":"receipt.inputs","t":1798373501441},{"run":"01MAVPKTJQY5YBDASCTM755NXR","seq":2,"event":"receipt.step","t":1798373501530},{"run":"01MAVPKTJQY5YBDASCTM755NXR","seq":3,"event":"warning","t":1798373501531,"code":"note.todo_present"},{"run":"01MAVPKTJQY5YBDASCTM755NXR","seq":4,"event":"result","t":1798373501531},{"run":"01MAVPKTJQY5YBDASCTM755NXR","seq":5,"event":"receipt.inputs","t":1798373501532},{"run":"01MAVPKTNJTZZ3WEDM1N2KZ67N","seq":2,"event":"receipt.step","t":1798373501621},{"run":"01MAVPKTNJTZZ3WEDM1N2KZ67N","seq":3,"event":"error","t":1798373501622,"code":"note.empty"},{"run":"01MAVPKTNJTZZ3WEDM1N2KZ67N","seq":4,"event":"receipt.inputs","t":1798373501622},{"run":"01MAVPKTRDP57H42PC8MXEARW0","seq":2,"event":"receipt.step","t":1798373501712},{"run":"01MAVPKTRDP57H42PC8MXEARW0","seq":3,"event":"receipt.step","t":1798373501713},{"run":"01MAVPKTV7TQA4XVFH2TRFJF21","seq":2,"event":"receipt.step","t":1798373501802},{"run":"01MAVPKTV7TQA4XVFH2TRFJF21","seq":3,"event":"receipt.step","t":1798373501802},{"run":"01MAVPKTV7TQA4XVFH2TRFJF21","seq":4,"event":"receipt.step","t":1798373501803},{"run":"01MAVPKTV7TQA4XVFH2TRFJF21","seq":5,"event":"result","t":1798373501803},{"run":"01MAVPKTV7TQA4XVFH2TRFJF21","seq":6,"event":"receipt.inputs","t":1798373501804},{"run":"01MAVPKTY2DAVQ1SQBFW07CFK0","seq":2,"event":"receipt.step","t":1798373501894},{"run":"01MAVPKTY2DAVQ1SQBFW07CFK0","seq":3,"event":"receipt.step","t":1798373501894},{"run":"01MAVPKTY2DAVQ1SQBFW07CFK0","seq":4,"event":"receipt.step","t":1798373501895},{"run":"01MAVPKTY2DAVQ1SQBFW07CFK0","seq":5,"event":"result","t":1798373501895},{"run":"01MAVPKTY2DAVQ1SQBFW07CFK0","seq":6,"event":"receipt.inputs","t":1798373501896}],"_schema":{"id":"parley-vous.lens","version":"2.0.0"},"authority":{"policy":{"id":"local-user","version":"1.0.0"},"disclosure":"authorized_scope","narrowing":"none"},"evidence":{"identity":"unidentified","stable":"unknown","sources":[]},"coverage":{"scope":"window","basis":"listing","inventory":"established","examined":"whole"},"validation":{"unvalidated":0}}
```

## Captured drill-down query (`openRecords`)

The drill-down opens the 5 supporting `(run, seq)` records by identity:

```jsonl
{"event":"query","t":1798373502090,"seq":3,"run":"01MAVPKV49041SC1BSP3ZBR1EM","producer":{"tool":"parley-vous","v":"0.1.0","hostname":"unknown"},"asker":{"cwd":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-cold-resume-LLpTcT","task":"flyingrobots/parley-vous#139","tool":"cold-resume-walkthrough"},"budget":{"records":5},"note":"Open supporting records","records":[{"run":"01MAVPKTJQY5YBDASCTM755NXR","seq":3},{"run":"01MAVPKTNJTZZ3WEDM1N2KZ67N","seq":3},{"run":"01MAVPKTRDP57H42PC8MXEARW0","seq":2},{"run":"01MAVPKTV7TQA4XVFH2TRFJF21","seq":5},{"run":"01MAVPKTY2DAVQ1SQBFW07CFK0","seq":5}],"view":"what-failed","window":{"axis":"writer_t","from":1798373500439,"to":1798373502896},"_schema":{"id":"parley-vous.query","version":"1.0.0"},"authority":{"source":"named","policy":{"id":"local-user","version":"1.0.0"}}}
```

## What the history cannot establish

A fresh reader working only from these receipts can establish which runs started, which ended,
their outcomes, the exact `(run, seq)` records supporting each statement, and that runs
`01MAVPKTV7TQA4XVFH2TRFJF21` and `01MAVPKTY2DAVQ1SQBFW07CFK0` share one `inv` yet returned different results. It
**cannot establish**:

| Gap | Why the history is silent |
| --- | --- |
| Why the divergent pair returned 5 and 6 | `word-count` read an ambient offset file that was not declared in `inputs`, so `inv` and `receipt.inputs` did not change between runs. |
| Whether the interrupted run did work after its last step | `01MAVPKTRDP57H42PC8MXEARW0` terminated before emitting `end` or `receipt.inputs`; the absence of `end` leaves its outcome `undetermined`, not failed or succeeded. |
| Whether any runs occurred outside the read window | A query answers only over the explicit `window` it recorded (`from`..`to`). |
