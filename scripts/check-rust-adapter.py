"""Install a Rust consumer and check its real streams and receipt with the repository doctor."""
import json
import os
import pwd
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


def _host_config_path() -> Path:
    return Path(pwd.getpwuid(os.geteuid()).pw_dir) / ".config/parley-vous/host.json"


class NativeAdapter(unittest.TestCase):
    def test_installed_writer_and_reader(self) -> None:
        with tempfile.TemporaryDirectory() as scratch:
            directory = Path(scratch).resolve()
            subprocess.run([
                "cargo", "install", "--locked", "--debug", "--example", "native_tool",
                "--path", str(ROOT / "crates/parley-vous"), "--root", str(directory / "install"),
            ], cwd=ROOT, check=True)
            program = directory / "install/bin/native_tool"
            env = {**os.environ, "HOME": str(directory), "XDG_STATE_HOME": str(directory / "state"),
                   "PARLEY_VOUS_HISTORY": "off"}
            # Unix argv is bytes. Refuse invalid UTF-8 before a receipt or output is created.
            invalid = subprocess.run([program, b"private-\xff"], cwd=directory, env=env, capture_output=True)
            self.assertNotEqual(invalid.returncode, 0)
            self.assertEqual(invalid.stdout, b"")
            self.assertIn(b"bridge.not_unicode", invalid.stderr)
            self.assertNotIn(b"private-", invalid.stderr)
            self.assertFalse((directory / ".parley-vous").exists())

            with self.subTest(command="count"):
                process = subprocess.run([program, "count"], cwd=directory, env=env, capture_output=True)
                self.assertEqual(process.returncode, 0, process.stderr)
                stdout, stderr = directory / "out", directory / "err"
                stdout.write_bytes(process.stdout)
                stderr.write_bytes(process.stderr)
                records = [json.loads(line) for line in process.stdout.splitlines()]
                receipt = Path(records[0]["paths"]["receipt"])
                self.assertEqual(records[1]["value"], 9007199254740993)
                self.assertEqual(json.loads(process.stderr)["code"], "sample.notice")
                tool_run = records[0]["run"]
                doctor = subprocess.run(["bun", "run", "scripts/doctor.ts", "--stdout", stdout,
                                         "--stderr", stderr, "--receipt", receipt],
                                        cwd=ROOT, capture_output=True)
                self.assertEqual(doctor.returncode, 0, doctor.stdout + doctor.stderr)
                self.assertTrue(json.loads(doctor.stdout.splitlines()[-1])["passed"])

            with self.subTest(command="query"):
                before_receipts = sorted((directory / ".parley-vous/receipts").glob("*.jsonl"))
                process = subprocess.run([program, "query"], cwd=directory, env=env, capture_output=True)
                host_cfg = _host_config_path()
                if process.returncode == 0:
                    self.assertTrue(
                        host_cfg.exists(),
                        f"native_tool query succeeded without {host_cfg}; authority boundary bypassed",
                    )
                    stdout, stderr = directory / "query.out", directory / "query.err"
                    stdout.write_bytes(process.stdout)
                    stderr.write_bytes(process.stderr)
                    records = [json.loads(line) for line in process.stdout.splitlines()]
                    receipt = Path(records[0]["paths"]["receipt"])
                    lens = next(r for r in records if r["event"] == "lens")
                    self.assertIn(tool_run, [r["run"] for r in lens["runs"]])
                    doctor = subprocess.run(["bun", "run", "scripts/doctor.ts", "--stdout", stdout,
                                             "--stderr", stderr, "--receipt", receipt],
                                            cwd=ROOT, capture_output=True)
                    self.assertEqual(doctor.returncode, 0, doctor.stdout + doctor.stderr)
                    self.assertTrue(json.loads(doctor.stdout.splitlines()[-1])["passed"])
                elif process.returncode == 3:
                    # Local-user authority is not established on this host (absent or disabled
                    # <pw_dir>/.config/parley-vous/host.json): validate the structured refusal
                    # and verify no receipt was created.
                    self.assertEqual(process.stdout, b"")
                    stderr_text = process.stderr.decode("utf-8").strip()
                    self.assertIn("authority.", stderr_text, process.stderr)
                    if not host_cfg.exists():
                        self.assertIn("authority.policy_not_applicable", stderr_text, process.stderr)
                    after_receipts = sorted((directory / ".parley-vous/receipts").glob("*.jsonl"))
                    self.assertEqual(before_receipts, after_receipts)
                    sys.stderr.write(
                        f"[check-rust-adapter] note: native_tool query refused with "
                        f"{stderr_text!r}; successful Rust read path was not exercised on this host.\n"
                    )
                else:
                    self.fail(
                        f"unexpected native_tool query exit {process.returncode}: "
                        f"stdout={process.stdout!r} stderr={process.stderr!r}"
                    )


if __name__ == "__main__":
    unittest.main()
