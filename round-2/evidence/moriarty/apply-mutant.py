#!/usr/bin/env python3
"""Apply a named mutation to a scratch copy. Never writes the sealed worktree."""
import sys
from pathlib import Path

def main() -> int:
    if len(sys.argv) != 3:
        print("usage: apply-mutant.py TREE NAME", file=sys.stderr)
        return 2
    tree = Path(sys.argv[1])
    name = sys.argv[2]
    if name == "flip-from-beside-origin-contract-valid":
        path = tree / "conformance/og/OG-01/records.jsonl"
        text = path.read_text()
        old = '"name":"neg-contract-from-beside-origin","group":"contract_negative","id":"parley-vous.receipt.head","schema_valid":true,"contract_valid":false'
        new = '"name":"neg-contract-from-beside-origin","group":"contract_negative","id":"parley-vous.receipt.head","schema_valid":true,"contract_valid":true'
        if old not in text:
            print("fixture marker missing", file=sys.stderr)
            return 1
        path.write_text(text.replace(old, new, 1))
        return 0
    if name == "always-true-contract":
        path = tree / "scripts/provenance-members.test.ts"
        text = path.read_text()
        old = """function satisfiesProvenanceContract(record: Record<string, unknown>): boolean {
  return descriptorsKeepFromAndOriginApart(record) && derivationKeepsInv(record);
}"""
        new = """function satisfiesProvenanceContract(record: Record<string, unknown>): boolean {
  return true;
}"""
        if old not in text:
            print("suite helper missing", file=sys.stderr)
            return 1
        path.write_text(text.replace(old, new, 1))
        return 0
    if name == "skip-derivation-rule":
        path = tree / "scripts/provenance-members.test.ts"
        text = path.read_text()
        old = """function derivationKeepsInv(record: Record<string, unknown>): boolean {
  if (!Object.hasOwn(record, "inv_derivation")) return true;
  return Object.hasOwn(record, "inv");
}"""
        new = """function derivationKeepsInv(record: Record<string, unknown>): boolean {
  return true;
}"""
        if old not in text:
            print("derivation helper missing", file=sys.stderr)
            return 1
        path.write_text(text.replace(old, new, 1))
        return 0
    if name == "skip-exclusivity-rule":
        path = tree / "scripts/provenance-members.test.ts"
        text = path.read_text()
        old = """function descriptorsKeepFromAndOriginApart(record: Record<string, unknown>): boolean {
  const inputs = record.inputs;
  if (!Array.isArray(inputs)) return true;
  for (const item of inputs) {
    if (typeof item !== "object" || item === null || Array.isArray(item)) continue;
    const descriptor = item as Record<string, unknown>;
    if (Object.hasOwn(descriptor, "from") && Object.hasOwn(descriptor, "origin")) return false;
  }
  return true;
}"""
        new = """function descriptorsKeepFromAndOriginApart(record: Record<string, unknown>): boolean {
  return true;
}"""
        if old not in text:
            print("exclusivity helper missing", file=sys.stderr)
            return 1
        path.write_text(text.replace(old, new, 1))
        return 0
    print(f"unknown mutant {name}", file=sys.stderr)
    return 2

if __name__ == "__main__":
    raise SystemExit(main())
