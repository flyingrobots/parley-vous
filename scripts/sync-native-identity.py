"""Record the linked core version and both generated schema identities in the Rust adapter."""
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def main() -> None:
    metadata = subprocess.run(
        ["cargo", "metadata", "--format-version=1", "--locked", "--no-deps"],
        cwd=ROOT, capture_output=True, check=True, text=True,
    )
    core = next(p for p in json.loads(metadata.stdout)["packages"] if p["name"] == "parley-vous-core")
    manifest = json.loads((ROOT / "generated/manifest.json").read_text(encoding="utf-8"))
    pins = {"core": core["version"], "schemaSetDigest": manifest["bundle"]["schemaSetDigest"],
            "bridgeSetDigest": manifest["bridge"]["bridgeSetDigest"]}
    (ROOT / "crates/parley-vous/core-identity.json").write_text(
        json.dumps(pins, indent=2) + "\n", encoding="utf-8",
    )


if __name__ == "__main__":
    main()
