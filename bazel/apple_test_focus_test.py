"""Check foreground turns through the hosted runner's launch boundary."""

import fcntl
from pathlib import Path
import socket
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from apple_test_focus import run


class ForegroundTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.path = Path(folder.name)
        self.peer = self.open_lock("bae-foreground.lock")
        self.iphone = self.open_lock("bae-iphone.lock")

    def open_lock(self, name):
        file = (self.path / name).open("a")
        self.addCleanup(file.close)
        return file

    def assert_busy(self, file):
        with self.assertRaises(BlockingIOError):
            self.take(file)

    def take(self, file):
        fcntl.flock(file, fcntl.LOCK_EX | fcntl.LOCK_NB)

    def connect(self, token=None):
        port, secret = self.address.split(":")
        client = socket.create_connection(("127.0.0.1", int(port)), timeout=5)
        client.sendall(((token or secret) + "\n").encode())
        return client

    def launch(self, cases, platform="mac", status=0):
        def xcode(command, env):
            self.address = env["TEST_RUNNER_BAE_FOREGROUND"]
            cases()
            return subprocess.CompletedProcess(command, status)

        with patch("apple_test_focus.subprocess.run", side_effect=xcode):
            self.assertEqual(run(self.path, platform, ["xcodebuild"]), status)

    def test_launch_reserves_focus_until_registration(self):
        def cases():
            self.assert_busy(self.peer)
            with self.connect("wrong") as stranger:
                self.assertEqual(stranger.recv(1), b"")
            self.assert_busy(self.peer)
            with self.connect() as host:
                self.assertEqual(host.recv(1), b"R")
                self.take(self.peer)

        self.launch(cases)

    def test_two_turns_in_one_iphone_launch_then_exit_on_failure(self):
        def cases():
            self.assert_busy(self.iphone)
            with self.connect() as host:
                self.assertEqual(host.recv(1), b"R")
                for _ in range(2):
                    self.take(self.peer)
                    host.sendall(b"A")
                    host.setblocking(False)
                    with self.assertRaises(BlockingIOError):
                        host.recv(1)
                    fcntl.flock(self.peer, fcntl.LOCK_UN)
                    host.settimeout(5)
                    self.assertEqual(host.recv(1), b"F")
                    self.assert_busy(self.peer)
                    host.sendall(b"D")
                    self.assertEqual(host.recv(1), b"D")
                    self.assert_busy(self.iphone)

        self.launch(cases, "iphone", status=65)
        self.take(self.iphone)
        self.take(self.peer)

    def test_a_host_restart_releases_focus_and_registers_again(self):
        def cases():
            with self.connect() as first:
                self.assertEqual(first.recv(1), b"R")
                first.sendall(b"A")
                self.assertEqual(first.recv(1), b"F")
                self.assert_busy(self.peer)
            with self.connect() as second:
                self.assertEqual(second.recv(1), b"R")
                self.take(self.peer)

        self.launch(cases)

    def test_a_missing_host_cannot_report_success(self):
        with self.assertRaisesRegex(RuntimeError, "did not register"):
            self.launch(lambda: None)
        self.take(self.peer)


if __name__ == "__main__":
    unittest.main()
