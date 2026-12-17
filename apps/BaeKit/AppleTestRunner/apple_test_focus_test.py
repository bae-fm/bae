"""Check foreground turns through the hosted runner's launch boundary."""

from contextlib import redirect_stderr, redirect_stdout
import fcntl
import os
from pathlib import Path
from select import select
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import unittest

from apple_test_focus import run


def take(file):
    fcntl.flock(file, fcntl.LOCK_EX | fcntl.LOCK_NB)


class ControlledHost:
    def __init__(self, folder):
        self.folder = folder
        port, self.token = os.environ["TEST_RUNNER_BAE_FOREGROUND"].split(":")
        self.port = int(port)
        self.check = unittest.TestCase()

    def connect(self, token=None):
        client = socket.create_connection(("127.0.0.1", self.port), timeout=5)
        client.sendall(((token or self.token) + "\n").encode())
        return client

    def begin(self, client):
        self.check.assertEqual(client.recv(1), b"L")
        client.sendall(b"P")
        self.check.assertEqual(client.recv(1), b"R")

    def assert_busy(self, file):
        with self.check.assertRaises(BlockingIOError):
            take(file)

    def cases(self):
        with (self.folder / "bae-foreground.lock").open("a") as peer:
            self.assert_busy(peer)
            with self.connect("wrong") as stranger:
                self.check.assertEqual(stranger.recv(1), b"")
            with self.connect() as host:
                self.check.assertEqual(host.recv(1), b"L")
                self.assert_busy(peer)
                host.sendall(b"P")
                self.check.assertEqual(host.recv(1), b"R")
                for _ in range(2):
                    take(peer)
                    host.sendall(b"A")
                    host.setblocking(False)
                    with self.check.assertRaises(BlockingIOError):
                        host.recv(1)
                    host.settimeout(5)
                    fcntl.flock(peer, fcntl.LOCK_UN)
                    self.check.assertEqual(host.recv(1), b"F")
                    self.assert_busy(peer)
                    host.sendall(b"D")
                    self.check.assertEqual(host.recv(1), b"D")
                host.sendall(b"E")
                self.check.assertEqual(host.recv(1), b"E")

    def crash(self):
        with (self.folder / "bae-foreground.lock").open("a") as peer, (
            self.folder / "bae-iphone.lock"
        ).open("a") as iphone:
            with subprocess.Popen([sys.executable, "-c", "import signal; signal.pause()"]) as child:
                waiting = threading.Event()
                acquired = threading.Event()

                def wait_for_turn():
                    with (self.folder / "bae-foreground.lock").open("a") as waiting_peer:
                        waiting.set()
                        fcntl.flock(waiting_peer, fcntl.LOCK_EX)
                        acquired.set()

                try:
                    with self.connect() as host:
                        self.begin(host)
                        host.sendall(b"A")
                        self.check.assertEqual(host.recv(1), b"F")
                        threading.Thread(target=wait_for_turn, daemon=True).start()
                        self.check.assertTrue(waiting.wait(5))
                        self.assert_busy(peer)
                        self.assert_busy(iphone)
                        print("First failure from the test host.", flush=True)
                        # Try a replacement even if the runner sends cancellation
                        # as soon as we close the first host's connection.
                        previous = signal.pthread_sigmask(signal.SIG_BLOCK, [signal.SIGINT])
                    try:
                        with self.check.assertRaises(ConnectionRefusedError):
                            self.connect()
                    finally:
                        signal.pthread_sigmask(signal.SIG_SETMASK, previous)
                    threading.Event().wait(5)
                except KeyboardInterrupt:
                    self.assert_busy(peer)
                    self.assert_busy(iphone)
                    self.check.assertFalse(acquired.is_set())
                    child.wait(timeout=3)
                    print("The command cleaned up its child.", flush=True)
                    return
                self.check.fail("The runner did not interrupt the crashed command.")


class ForegroundTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.path = Path(folder.name)

    def launch(self, case, platform="mac"):
        command = [sys.executable, __file__, "child", str(self.path), case]
        with (self.path / "command.log").open("w+") as log, redirect_stdout(log), redirect_stderr(log):
            status = run(self.path, platform, command)
            log.seek(0)
            return status, log.read()

    def assert_available(self, name):
        with (self.path / name).open("a") as file:
            take(file)

    def runner(self):
        process = subprocess.Popen(
            [sys.executable, __file__, "runner", str(self.path)],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, bufsize=0,
        )
        self.addCleanup(self.stop, process)
        return process

    def stop(self, process):
        process.stdin.close()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
            self.fail("The foreground runner stayed up after its host exited.")
        finally:
            process.stdout.close()

    def notice(self, process, prefix):
        while True:
            self.assertTrue(select([process.stdout], [], [], 5)[0], f"No {prefix} notice")
            line = process.stdout.readline().decode().strip()
            self.assertTrue(line, f"The runner exited before {prefix}")
            if line.startswith(prefix):
                return line

    def register(self, process):
        port, token = self.notice(process, "host ").split()[1].split(":")
        client = socket.create_connection(("127.0.0.1", int(port)), timeout=5)
        self.addCleanup(client.close)
        client.sendall((token + "\n").encode())
        self.assertEqual(client.recv(1), b"L")
        self.exchange(client, b"P", b"R")
        return client

    def exchange(self, client, request, reply):
        client.sendall(request)
        self.assertEqual(client.recv(1), reply)

    def waiting_case(self):
        owner = self.register(self.runner())
        process = self.runner()
        waiting = self.register(process)
        self.exchange(owner, b"A", b"F")
        waiting.sendall(b"A")
        self.notice(process, "Foreground case queued")
        return owner, process, waiting

    def test_waiting_case_precedes_a_later_launch(self):
        owner, process, waiting = self.waiting_case()
        later = self.runner()
        self.notice(later, "Foreground launch queued")
        self.exchange(owner, b"D", b"D")
        self.assertEqual(waiting.recv(1), b"F")
        self.exchange(waiting, b"D", b"D")
        self.assertIn("held", self.notice(process, "Foreground case waited"))
        last = self.register(later)
        for client in (owner, waiting, last):
            self.exchange(client, b"E", b"E")

    def test_waiting_case_precedes_an_immediate_reacquisition(self):
        owner, _, waiting = self.waiting_case()
        self.exchange(owner, b"DA", b"D")
        self.assertEqual(waiting.recv(1), b"F")
        self.exchange(waiting, b"D", b"D")
        self.assertEqual(owner.recv(1), b"F")
        self.exchange(owner, b"D", b"D")
        for client in (owner, waiting):
            self.exchange(client, b"E", b"E")

    def test_a_disconnected_waiter_leaves_before_the_owner_releases(self):
        owner, process, waiting = self.waiting_case()
        later = self.runner()
        self.notice(later, "Foreground launch queued")
        waiting.close()
        self.assertIn("interrupted", self.notice(process, "Foreground case waited"))
        self.assertNotEqual(process.wait(timeout=5), 0)
        self.exchange(owner, b"D", b"D")
        last = self.register(later)
        for client in (owner, last):
            self.exchange(client, b"E", b"E")

    def test_a_killed_waiter_leaves_no_turn(self):
        owner = self.register(self.runner())
        self.exchange(owner, b"A", b"F")
        killed = self.runner()
        self.notice(killed, "Foreground launch queued")
        killed.kill()
        killed.wait(timeout=5)
        later = self.runner()
        self.assertEqual(self.notice(later, "Foreground launch queued"), "Foreground launch queued behind 1")
        self.exchange(owner, b"D", b"D")
        last = self.register(later)
        for client in (owner, last):
            self.exchange(client, b"E", b"E")
        self.assertEqual(list((self.path / "bae-foreground").glob("*.turn")), [])

    def test_healthy_launch_releases_focus_between_cases(self):
        status, output = self.launch("cases")
        self.assertEqual(status, 0, output)
        self.assertEqual(output.count("Foreground launch waited"), 1, output)
        self.assertEqual(output.count("Foreground case waited"), 2, output)
        self.assertNotIn("interrupted", output)
        self.assert_available("bae-foreground.lock")

    def test_crash_stops_the_command_and_refuses_replay(self):
        status, output = self.launch("crash", "iphone")
        self.assertNotEqual(status, 0)
        self.assertEqual(output.count("First failure from the test host."), 1, output)
        self.assertIn("The command cleaned up its child.", output)
        self.assertIn("exited before its test bundle finished", output)
        self.assertRegex(output, r"Foreground case waited .* held .* interrupted")
        self.assert_available("bae-foreground.lock")
        self.assert_available("bae-iphone.lock")

    def test_a_missing_host_cannot_report_success(self):
        status, output = self.launch("missing")
        self.assertNotEqual(status, 0)
        self.assertIn("did not register", output)
        self.assert_available("bae-foreground.lock")


if __name__ == "__main__":
    if sys.argv[1:2] == ["runner"]:
        # The parent speaks the host protocol while a real child stays
        # alive until the parent closes its input or the runner stops it.
        sys.exit(run(Path(sys.argv[2]), "mac", [sys.executable, __file__, "address"]))
    elif sys.argv[1:2] == ["address"]:
        print("host " + os.environ["TEST_RUNNER_BAE_FOREGROUND"], flush=True)
        sys.stdin.buffer.read(1)
    elif sys.argv[1:2] == ["child"]:
        host = ControlledHost(Path(sys.argv[2]))
        if sys.argv[3] == "cases":
            host.cases()
        elif sys.argv[3] == "crash":
            host.crash()
    else:
        unittest.main()
