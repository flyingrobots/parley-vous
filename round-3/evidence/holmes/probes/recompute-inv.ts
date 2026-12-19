// Recompute inv from preserved receipt heads with the candidate writer's computeInv.
import { readFileSync, writeFileSync } from "node:fs";
import { computeInv } from "$TMPDIR/…";

const heads = [
  "success-name-world",
  "success-default",
  "success-equals-world",
  "success-name-ada",
  "success-omitted-command",
  "success-no-args",
];

const rows = [];
for (const id of heads) {
  const text = readFileSync(`round-3/evidence/holmes/probes/artifacts/${id}/receipt-0.jsonl`, "utf8");
  const head = JSON.parse(text.split("\n")[0] ?? "{}") as {
    tool: string;
    v: string;
    command?: string;
    resolved: { command: string };
    inputs: { path: string; role?: string; sha256?: string }[];
    inv?: string;
  };
  const recomputed = computeInv({
    tool: head.tool,
    v: head.v,
    command: head.resolved.command,
    resolved: head.resolved,
    inputs: head.inputs,
  });
  rows.push({
    id,
    recorded_inv: head.inv ?? null,
    recomputed_inv: recomputed ?? null,
    match: recomputed === head.inv,
    resolved: head.resolved,
    inputs: head.inputs,
  });
}

const out = { command_field_from_resolved: true, rows };
writeFileSync("https://github.com/flyingrobots/parley-vous/blob/baker-street/pr-664/round-3/evidence/holmes/probes/recompute-inv.results.json", JSON.stringify(out, null, 2) + "\n");
console.log(JSON.stringify(out, null, 2));
if (rows.some((r) => !r.match)) process.exit(1);
