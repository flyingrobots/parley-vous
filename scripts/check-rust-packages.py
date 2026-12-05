"""Build the exact core and adapter Cargo archives in a temporary directory outside the checkout."""

import hashlib
import json
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def package(name: str, target: Path, *args: str) -> Path:
    subprocess.run(
        ["cargo", "package", "--locked", "-p", name, "--target-dir", str(target), *args],
        cwd=ROOT, check=True,
    )
    archives = sorted((target / "package").glob(f"{name}-[0-9]*.crate"))
    if len(archives) != 1:
        raise RuntimeError(f"expected one {name} archive, got {archives}")
    return archives[0]


def check_distribution(archive: Path, *config: str) -> None:
    extracted = archive.with_suffix("")
    for name in ("LICENSE", "NOTICE"):
        if (extracted / name).read_bytes() != (ROOT / name).read_bytes():
            raise RuntimeError(f"{archive.name} ships different {name} bytes")
    build = archive.parent.parent / "distribution-tests" / archive.stem
    subprocess.run(["cargo", "test", "--offline", "--locked", "--no-run",
                    "--target-dir", str(build), *config],
                   cwd=extracted, check=True)


def check() -> None:
    with tempfile.TemporaryDirectory(prefix="parley-native-packages-") as temp:
        target = Path(temp) / "target"
        core = package("parley-vous-core", target)
        check_distribution(core)
        packaged = core.with_suffix("")
        assets = packaged / "schema-data"
        canonical = [ROOT / "generated/manifest.json", *(ROOT / "schemas").glob("*.schema.json"),
                     *(ROOT / "generated/bridge").glob("*.schema.json")]
        expected = {p.relative_to(ROOT) for p in canonical}
        actual = {p.relative_to(assets) for p in assets.rglob("*") if p.is_file()}
        if actual != expected or any((assets / p).read_bytes() != (ROOT / p).read_bytes() for p in expected):
            raise RuntimeError("core archive schema inputs differ from the generated source files")
        # Use the core bytes Cargo just verified in place of its first registry release.
        # Third-party dependencies come from the workspace lockfile through Cargo itself.
        vendor = Path(temp) / "vendor"
        subprocess.run(["cargo", "vendor", "--locked", "--versioned-dirs", str(vendor)],
                       cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
        source = vendor / core.stem
        shutil.copytree(packaged, source)
        checksums = {p.relative_to(source).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
                     for p in source.rglob("*") if p.is_file()}
        (source / ".cargo-checksum.json").write_text(json.dumps({
            "files": checksums, "package": hashlib.sha256(core.read_bytes()).hexdigest(),
        }), encoding="utf-8")
        config = ["--config", 'source.crates-io.replace-with="vendor"',
                  "--config", f"source.vendor.directory={json.dumps(str(vendor))}"]
        adapter = package("parley-vous", target, "--offline", *config)
        subprocess.run(["bun", "scripts/release-gate.ts", "verify-core", str(adapter)], cwd=ROOT, check=True)
        check_distribution(adapter, *config)
        # Inspect Cargo's normalized dependency as an installed consumer sees it.
        metadata = subprocess.check_output(
            ["cargo", "metadata", "--offline", "--locked", "--format-version", "1", "--no-deps", *config],
            cwd=adapter.with_suffix(""), text=True,
        )
        dependency, = [dep for dep in json.loads(metadata)["packages"][0]["dependencies"]
                       if dep["name"] == "parley-vous-core"]
        version = core.stem.removeprefix("parley-vous-core-")
        if dependency["req"] != f"={version}" or dependency.get("path") or dependency.get("registry") is not None or dependency["source"] != "registry+https://github.com/rust-lang/crates.io-index":
            raise RuntimeError(f"packaged adapter must require exactly core {version} from the registry")


if __name__ == "__main__":
    check()
