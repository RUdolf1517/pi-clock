"""Linux smoke test for the debug binary, run after cargo test."""
import fcntl
import os
import pty
import select
import signal
import struct
import subprocess
import termios
import time
import unittest


class TerminalTest(unittest.TestCase):
    def setUp(self):
        self.master, self.slave = pty.openpty()
        self.addCleanup(os.close, self.master)
        self.addCleanup(os.close, self.slave)

    def resize(self, width, height):
        size = struct.pack("HHHH", height, width, 0, 0)
        fcntl.ioctl(self.slave, termios.TIOCSWINSZ, size)

    def read_until(self, text):
        data = bytearray()
        deadline = time.monotonic() + 3
        while time.monotonic() < deadline:
            if select.select([self.master], [], [], 0.2)[0]:
                data.extend(os.read(self.master, 65535))
                if text.encode() in data:
                    return data
        self.fail(f"Missing {text!r} in {data[-250:]!r}")

    def test_controls_and_restore(self):
        for key in (b"q", b"\x1b", b"\x03"):
            with self.subTest(key=key):
                self.resize(80, 24)
                original = termios.tcgetattr(self.slave)
                process = subprocess.Popen(
                    ["target/debug/pi-clock", "--no-tray"],
                    stdin=self.slave, stdout=self.slave, stderr=self.slave,
                )
                try:
                    self.read_until("справка")
                    os.write(self.master, b"\x1b[A?")
                    self.read_until("скрыть")
                    os.write(self.master, b"c")
                    self.read_until("скрыть")
                    os.write(self.master, b"?")
                    self.assertNotIn(b"\x1b[1;38;5;", self.read_until("справка"))
                    self.resize(36, 8)
                    process.send_signal(signal.SIGWINCH)
                    self.read_until("q выход")
                    self.resize(80, 24)
                    process.send_signal(signal.SIGWINCH)
                    self.read_until("π-ЧАСЫ")
                    os.write(self.master, key)
                    self.assertEqual(process.wait(timeout=3), 0)
                    self.assertEqual(termios.tcgetattr(self.slave), original)
                finally:
                    if process.poll() is None:
                        process.kill()
                        process.wait()
                    self.read_until("\x1b[?1049l")


if __name__ == "__main__":
    unittest.main()
