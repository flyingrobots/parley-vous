// Canonical TypeScript reader validation of contract-negative lines.
import { validator } from "$TMPDIR/…";

const v = validator();

const fromBesideOrigin = {
  event: "receipt.head",
  t: 1766091600010,
  seq: 1,
  run: "01MA7A0000000000000000000C",
  tool: "consume",
  v: "0.1.0",
  argv: ["consume"],
  resolved: {},
  inputs: [{
    path: "build/tokens.json",
    from: { run: "01MA7A0000000000000000000A", slot: "tokens" },
    origin: "external",
  }],
  _schema: { id: "parley-vous.receipt.head", version: "1.0.0" },
};

const derivationWithoutInv = {
  event: "receipt.head",
  t: 1766091600020,
  seq: 1,
  run: "01MA7A0000000000000000000C",
  tool: "consume",
  v: "0.1.0",
  inv_derivation: "core/1",
  argv: ["consume"],
  resolved: {},
  inputs: [],
  _schema: { id: "parley-vous.receipt.head", version: "1.0.0" },
};

const unlistedOrigin = {
  event: "receipt.head",
  t: 1766091700002,
  seq: 1,
  run: "01MA7B0000000000000000000E",
  tool: "consume",
  v: "0.1.0",
  argv: ["consume"],
  resolved: {},
  inputs: [{ path: "cache/blob", origin: "vendor-mirror" }],
  _schema: { id: "parley-vous.receipt.head", version: "1.0.0" },
};

const golden = {
  event: "receipt.head",
  t: 1766091600003,
  seq: 1,
  run: "01MA7A0000000000000000000C",
  tool: "consume",
  v: "0.1.0",
  inv: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  inv_derivation: "core/1",
  triggered_by: { run: "01MA7A0000000000000000000F", seq: 2 },
  argv: ["consume"],
  resolved: {},
  inputs: [{ path: "build/tokens.json", from: { run: "01MA7A0000000000000000000A", slot: "tokens" } }],
  inputs_complete: "claimed_complete",
  _schema: { id: "parley-vous.receipt.head", version: "1.0.0" },
};

const cases = {
  golden: v.validate(golden),
  fromBesideOrigin: v.validate(fromBesideOrigin),
  derivationWithoutInv: v.validate(derivationWithoutInv),
  unlistedOrigin: v.validate(unlistedOrigin),
};

console.log(JSON.stringify(cases, null, 2));
