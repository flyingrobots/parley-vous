"""Install a Rust consumer and check its real streams and receipt with the repository doctor."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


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
            for command in ("count", "query"):
                with self.subTest(command=command):
                    process = subprocess.run([program, command], cwd=directory, env=env, capture_output=True)
                    self.assertEqual(process.returncode, 0, process.stderr)
                    stdout, stderr = directory / "out", directory / "err"
                    stdout.write_bytes(process.stdout)
                    stderr.write_bytes(process.stderr)
                    records = [json.loads(line) for line in process.stdout.splitlines()]
                    receipt = Path(records[0]["paths"]["receipt"])
                    if command == "count":
                        self.assertEqual(records[1]["value"], 9007199254740993)
                        self.assertEqual(json.loads(process.stderr)["code"], "sample.notice")
                        tool_run = records[0]["run"]
                    else:
                        lens = next(r for r in records if r["event"] == "lens")
                        self.assertIn(tool_run, [r["run"] for r in lens["runs"]])
                    doctor = subprocess.run(["bun", "run", "scripts/doctor.ts", "--stdout", stdout,
                                             "--stderr", stderr, "--receipt", receipt],
                                            cwd=ROOT, capture_output=True)
                    self.assertEqual(doctor.returncode, 0, doctor.stdout + doctor.stderr)
                    self.assertTrue(json.loads(doctor.stdout.splitlines()[-1])["passed"])


if __name__ == "__main__":
    unittest.main()
