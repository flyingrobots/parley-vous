"""Build the exact core and adapter Cargo archives in a temporary directory outside the checkout."""

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def cargo_env(toolchain: str | None) -> tuple[list[str], dict[str, str]]:
    env = dict(os.environ)
    if not toolchain:
        return ["cargo"], env
    cargo_bin = subprocess.check_output(
        ["rustup", "which", "--toolchain", toolchain, "cargo"],
        text=True,
    ).strip()
    rustc_bin = subprocess.check_output(
        ["rustup", "which", "--toolchain", toolchain, "rustc"],
        text=True,
    ).strip()
    rustdoc_bin = subprocess.check_output(
        ["rustup", "which", "--toolchain", toolchain, "rustdoc"],
        text=True,
    ).strip()
    env["RUSTC"] = rustc_bin
    env["RUSTDOC"] = rustdoc_bin
    env["PATH"] = f"{Path(cargo_bin).parent}{os.pathsep}{env.get('PATH', '')}"
    return [cargo_bin], env


def run_cargo(toolchain: str | None, args: list[str], cwd: Path, **kwargs: object) -> None:
    cmd, env = cargo_env(toolchain)
    subprocess.run([*cmd, *args], cwd=cwd, env=env, check=True, **kwargs)


def output_cargo(toolchain: str | None, args: list[str], cwd: Path) -> str:
    cmd, env = cargo_env(toolchain)
    return subprocess.check_output([*cmd, *args], cwd=cwd, env=env, text=True)


def check_list(name: str, toolchain: str | None, required: tuple[str, ...]) -> None:
    output = output_cargo(toolchain, ["package", "--list", "--locked", "-p", name], ROOT)
    entries = set(output.splitlines())
    missing = [item for item in required if item not in entries]
    if missing:
        raise RuntimeError(f"{name} package list is missing {missing}")


def package(name: str, target: Path, toolchain: str | None, *args: str) -> Path:
    run_cargo(toolchain, ["package", "--locked", "-p", name, "--target-dir", str(target), *args], ROOT)
    archives = sorted((target / "package").glob(f"{name}-[0-9]*.crate"))
    if len(archives) != 1:
        raise RuntimeError(f"expected one {name} archive, got {archives}")
    return archives[0]


def check_distribution(archive: Path, toolchain: str | None, *config: str) -> None:
    extracted = archive.with_suffix("")
    for name in ("LICENSE", "NOTICE"):
        if (extracted / name).read_bytes() != (ROOT / name).read_bytes():
            raise RuntimeError(f"{archive.name} ships different {name} bytes")
    build = archive.parent.parent / "distribution-tests" / archive.stem
    run_cargo(
        toolchain,
        ["test", "--offline", "--locked", "--no-run", "--target-dir", str(build), *config],
        extracted,
    )
    run_cargo(
        toolchain,
        ["test", "--doc", "--offline", "--locked", "--target-dir", str(build), *config],
        extracted,
    )
    run_cargo(
        toolchain,
        ["check", "--offline", "--locked", "--no-default-features", "--target-dir", str(build), *config],
        extracted,
    )


def check_consumer(
    core_extracted: Path,
    adapter_extracted: Path,
    core_version: str,
    adapter_version: str,
    temp: Path,
    toolchain: str | None,
    *config: str,
) -> None:
    consumer = temp / "consumer"
    (consumer / "tests").mkdir(parents=True)
    # `[patch.crates-io]` overrides the vendored archive with the freshly extracted sources
    # while third-party dependencies resolve from the vendored workspace lockfile.
    (consumer / "Cargo.toml").write_text(
        f"""[package]
name = "parley-vous-crate-consumer"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
parley-vous = "={adapter_version}"
parley-vous-core = "={core_version}"

[patch.crates-io]
parley-vous = {{ path = {json.dumps(str(adapter_extracted))} }}
parley-vous-core = {{ path = {json.dumps(str(core_extracted))} }}
""",
        encoding="utf-8",
    )
    (consumer / "tests" / "consumer.rs").write_text(
        """#[test]
fn extracted_archives_link_and_match_identity() {
    let core_id = parley_vous_core::bridge::Bridge::identity();
    let adapter_id = parley_vous::bridge::Bridge::identity();
    assert!(!core_id.is_empty());
    assert_eq!(core_id, adapter_id);
    #[cfg(unix)]
    {
        let _adapter = parley_vous::Adapter::new().expect("adapter identity check");
    }
}
""",
        encoding="utf-8",
    )
    build = temp / "consumer-target"
    run_cargo(toolchain, ["test", "--offline", "--target-dir", str(build), *config], consumer)
    run_cargo(
        toolchain,
        ["test", "--offline", "--no-default-features", "--target-dir", str(build), *config],
        consumer,
    )


def check(toolchain: str | None = None) -> None:
    check_list("parley-vous-core", toolchain, ("Cargo.toml", "LICENSE", "NOTICE", "src/lib.rs"))
    check_list("parley-vous", toolchain, ("Cargo.toml", "LICENSE", "NOTICE", "src/lib.rs", "core-identity.json"))
    with tempfile.TemporaryDirectory(prefix="parley-native-packages-") as temp_name:
        temp = Path(temp_name)
        target = temp / "target"
        core = package("parley-vous-core", target, toolchain)
        check_distribution(core, toolchain)
        packaged = core.with_suffix("")
        assets = packaged / "schema-data"
        def released_needed(p: Path) -> bool:
            schema_id = p.parent.name
            cur = ROOT / "schemas" / f"{schema_id}.schema.json"
            if not cur.is_file():
                return False
            cur_ver = json.loads(cur.read_text(encoding="utf-8")).get("properties", {}).get("_schema", {}).get("properties", {}).get("version", {}).get("const")
            rel_ver = p.name.removesuffix(".schema.json")
            return cur_ver != rel_ver
        canonical = [ROOT / "generated/manifest.json", *(ROOT / "schemas").glob("*.schema.json"),
                     *(p for p in (ROOT / "schemas/released").rglob("*.schema.json") if released_needed(p)),
                     *(ROOT / "generated/bridge").glob("*.schema.json")]
        expected = {
            (p.relative_to(ROOT / "schemas") if p.is_relative_to(ROOT / "schemas/released") else p.relative_to(ROOT))
            for p in canonical
        }
        actual = {p.relative_to(assets) for p in assets.rglob("*") if p.is_file()}
        def source_of(rel: Path) -> Path:
            return (ROOT / "schemas" / rel) if rel.parts and rel.parts[0] == "released" else (ROOT / rel)
        if actual != expected or any((assets / p).read_bytes() != source_of(p).read_bytes() for p in expected):
            raise RuntimeError("core archive schema inputs differ from the generated source files")
        # Use the core bytes Cargo just verified in place of its first registry release.
        # Third-party dependencies come from the workspace lockfile through Cargo itself.
        vendor = temp / "vendor"
        run_cargo(toolchain, ["vendor", "--locked", "--versioned-dirs", str(vendor)], ROOT, stdout=subprocess.DEVNULL)
        source = vendor / core.stem
        shutil.copytree(packaged, source)
        checksums = {p.relative_to(source).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
                     for p in source.rglob("*") if p.is_file()}
        (source / ".cargo-checksum.json").write_text(json.dumps({
            "files": checksums, "package": hashlib.sha256(core.read_bytes()).hexdigest(),
        }), encoding="utf-8")
        config = ["--config", 'source.crates-io.replace-with="vendor"',
                  "--config", f"source.vendor.directory={json.dumps(str(vendor))}"]
        adapter = package("parley-vous", target, toolchain, "--offline", *config)
        subprocess.run(["bun", "scripts/release-gate.ts", "verify-core", str(adapter)], cwd=ROOT, check=True)
        check_distribution(adapter, toolchain, *config)
        # Inspect Cargo's normalized dependency as an installed consumer sees it.
        metadata = output_cargo(
            toolchain,
            ["metadata", "--offline", "--locked", "--format-version", "1", "--no-deps", *config],
            adapter.with_suffix(""),
        )
        dependency, = [dep for dep in json.loads(metadata)["packages"][0]["dependencies"]
                       if dep["name"] == "parley-vous-core"]
        version = core.stem.removeprefix("parley-vous-core-")
        if dependency["req"] != f"={version}" or dependency.get("path") or dependency.get("registry") is not None or dependency["source"] != "registry+https://github.com/rust-lang/crates.io-index":
            raise RuntimeError(f"packaged adapter must require exactly core {version} from the registry")
        adapter_version = adapter.stem.removeprefix("parley-vous-")
        check_consumer(packaged, adapter.with_suffix(""), version, adapter_version, temp, toolchain, *config)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--toolchain", help="Optional rustup toolchain specifier (for example, 1.100.0).")
    args = parser.parse_args()
    check(args.toolchain)


if __name__ == "__main__":
    main()
