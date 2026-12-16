"""Check how the hosted test runner shares foreground access across launches."""

import fcntl
from pathlib import Path
import socket
import tempfile
import threading
import unittest

from apple_test_focus import Foreground, launch, lock


class ForegroundTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.path = Path(folder.name) / "foreground"
        for name in ("runner", "peer"):
            file = self.path.open("a")
            self.addCleanup(file.close)
            setattr(self, name, file)
        self.host = Foreground(None, self.runner)
        lock(self.runner)

    def client(self):
        client, server = socket.socketpair()
        self.addCleanup(client.close)
        self.addCleanup(server.close)
        client.settimeout(5)
        return client, server

    def request(self):
        client, server = self.client()
        client.sendall((self.host.token + "\n").encode())
        return client, server

    def assert_busy(self):
        with self.assertRaises(BlockingIOError):
            fcntl.flock(self.peer, fcntl.LOCK_EX | fcntl.LOCK_NB)

    def test_iphone_identity_stays_reserved_across_cases_and_releases_on_failure(self):
        folder = self.path.parent
        with (folder / "bae-iphone.lock").open("a") as other:
            with self.assertRaisesRegex(RuntimeError, "test failed"):
                with launch(folder, "iphone"), launch(folder, "mac"):
                    client, server = self.request()
                    self.host.handle(server)
                    self.assertEqual(client.recv(1), b"R")
                    with self.assertRaises(BlockingIOError):
                        fcntl.flock(other, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    raise RuntimeError("test failed")
            fcntl.flock(other, fcntl.LOCK_EX | fcntl.LOCK_NB)

    def test_launch_reserves_focus_until_the_host_registers(self):
        self.assert_busy()
        client, server = self.request()
        self.host.handle(server)
        self.assertEqual(client.recv(1), b"R")
        fcntl.flock(self.peer, fcntl.LOCK_EX | fcntl.LOCK_NB)

    def test_another_client_cannot_release_the_launch(self):
        client, server = self.client()
        client.sendall(b"wrong\n")
        self.host.handle(server)
        self.assert_busy()

    def test_a_case_waits_for_its_peer_and_disconnect_returns_the_turn(self):
        client, server = self.request()
        self.host.handle(server)
        lock(self.peer)
        case, connection = self.request()
        handling = threading.Thread(target=self.host.handle, args=(connection,))
        handling.start()
        try:
            case.setblocking(False)
            with self.assertRaises(BlockingIOError):
                case.recv(1)
            fcntl.flock(self.peer, fcntl.LOCK_UN)
            case.settimeout(5)
            self.assertEqual(case.recv(1), b"F")
            self.assert_busy()
        finally:
            case.close()
            handling.join(timeout=5)
        self.assertFalse(handling.is_alive())
        fcntl.flock(self.peer, fcntl.LOCK_EX | fcntl.LOCK_NB)


if __name__ == "__main__":
    unittest.main()
