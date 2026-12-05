"""Build the exact core and adapter Cargo archives in a temporary directory outside the checkout."""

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


def check() -> None:
    with tempfile.TemporaryDirectory(prefix="parley-native-packages-") as temp:
        target = Path(temp) / "target"
        core = package("parley-vous-core", target)
        # Cargo extracted and built this archive while verifying it. Stand in for its first
        # crates.io release with that source, so resolution never falls back to the checkout.
        packaged_core = core.with_suffix("")
        package("parley-vous", target, "--config", f'patch.crates-io.parley-vous-core.path="{packaged_core}"')


if __name__ == "__main__":
    check()
