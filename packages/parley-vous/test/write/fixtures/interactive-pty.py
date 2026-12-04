"""Run one fixture with a controlling terminal and independently redirected streams."""
import errno
import fcntl
import json
import os
from pathlib import Path
import pty
import select
import signal
import struct
import subprocess
import sys
import termios
import time


def session(slave, command):
    # Keep the session leader alive to inspect the terminal after the application exits.
    # Darwin revokes a controlling terminal when its session leader exits.
    fcntl.ioctl(slave, termios.TIOCSCTTY, 0)
    before = termios.tcgetattr(slave)
    signal.signal(signal.SIGINT, lambda *_: None)
    with subprocess.Popen(command) as child:
        status = child.wait()
    # Darwin marks pending input for reprocessing when canonical mode resumes.
    # A non-consuming queue query lets the kernel settle that transient state.
    if sys.platform == "darwin":
        fcntl.ioctl(slave, termios.FIONREAD, struct.pack("I", 0))
    Path("terminal-restored").write_text(str(termios.tcgetattr(slave) == before))
    return status if status >= 0 else 128 - status


def capture(mode, redirects, command):
    headless = mode == "headless"
    master, slave = (-1, -1) if headless else pty.openpty()
    terminal = bytearray()
    raw_at_ready = False
    if not headless:
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))
        command = [sys.executable, __file__, "session", str(slave), *command]

    try:
        with open("stdout.jsonl", "wb") as stdout, open("stderr.jsonl", "wb") as stderr:
            with subprocess.Popen(
                command, stdin=subprocess.DEVNULL,
                stdout=stdout if "out" in redirects else slave,
                stderr=stderr if "err" in redirects else slave,
                start_new_session=True,
                pass_fds=() if headless else (slave,),
            ) as child:
                try:
                    deadline = time.monotonic() + 6
                    while not headless:
                        if time.monotonic() > deadline:
                            raise TimeoutError(f"fixture timed out; terminal={bytes(terminal)!r}")
                        if not select.select([master], [], [], 0.05)[0]:
                            if child.poll() is not None:
                                break
                            continue
                        try:
                            data = os.read(master, 4096)
                        except OSError as error:
                            if error.errno != errno.EIO:
                                raise
                            break
                        if not data:
                            break
                        terminal.extend(data)
                        if not raw_at_ready and b"display-ready " in terminal:
                            raw_at_ready = not bool(termios.tcgetattr(slave)[3] & termios.ICANON)
                            if not raw_at_ready:
                                raise AssertionError("fixture announced readiness before raw mode")
                            if mode == "interrupt":
                                os.killpg(child.pid, signal.SIGINT)
                            else:
                                fcntl.ioctl(master, termios.TIOCSWINSZ, struct.pack("HHHH", 39, 101, 0, 0))
                                os.write(master, b"k")
                    status = child.wait(timeout=max(0.1, deadline - time.monotonic()))
                finally:
                    if child.poll() is None:
                        os.killpg(child.pid, signal.SIGKILL)
    finally:
        if not headless:
            os.close(master)
            os.close(slave)
    term_state = Path("terminal-restored")
    return {
        "status": status,
        "terminal": terminal.decode(errors="replace"),
        "stdout": Path("stdout.jsonl").read_text(),
        "stderr": Path("stderr.jsonl").read_text(),
        "rawAtReady": raw_at_ready,
        "restored": headless or (term_state.exists() and term_state.read_text() == "True"),
    }


if __name__ == "__main__":
    if sys.argv[1] == "session":
        sys.exit(session(int(sys.argv[2]), sys.argv[3:]))
    print(json.dumps(capture(sys.argv[1], sys.argv[2], sys.argv[3:])))
