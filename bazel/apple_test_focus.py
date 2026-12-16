"""Give hosted Apple tests turns in the foreground of this Mac."""

from contextlib import contextmanager
import fcntl
import os
from pathlib import Path
import secrets
import socket
import subprocess
import sys
import threading


def lock(file):
    fcntl.flock(file, fcntl.LOCK_EX)


class Foreground:
    """The iPhone app cannot open the Mac's lock file inside its sandbox.

    A host registers once over a private connection and requests a turn
    for each foreground test. The runner releases the lock on disconnect
    too, including when Xcode terminates a test that timed out.
    """

    def __init__(self, listener, file):
        self.listener = listener
        self.file = file
        self.token = secrets.token_hex(16)
        self.ready = False
        self.error = None

    def serve(self):
        try:
            while True:
                client, _ = self.listener.accept()
                with client:
                    try:
                        self.handle(client)
                    except (ConnectionError, TimeoutError):
                        # Xcode may kill the host and restart it for the
                        # remaining cases. The new process registers again.
                        continue
        except OSError as error:
            self.error = error
            self.listener.close()

    def handle(self, client):
        with client.makefile("rb") as stream:
            client.settimeout(5)
            if stream.readline(34) != (self.token + "\n").encode():
                return
            client.settimeout(None)
            # Before the first registration, the launch has the foreground.
            if not self.ready:
                fcntl.flock(self.file, fcntl.LOCK_UN)
                self.ready = True
            client.sendall(b"R")
            while request := stream.read(1):
                if request != b"A":
                    raise OSError("The app sent an invalid foreground request")
                lock(self.file)
                try:
                    client.sendall(b"F")
                    release = stream.read(1)
                finally:
                    fcntl.flock(self.file, fcntl.LOCK_UN)
                if not release:
                    return
                if release != b"D":
                    raise OSError("The app sent an invalid foreground release")
                client.sendall(b"D")

    def run(self, command):
        lock(self.file)
        self.listener.bind(("127.0.0.1", 0))
        self.listener.listen()
        port = self.listener.getsockname()[1]
        threading.Thread(target=self.serve, daemon=True).start()
        result = subprocess.run(
            command,
            env=dict(os.environ, TEST_RUNNER_BAE_FOREGROUND=f"{port}:{self.token}"),
        )
        if self.error:
            raise self.error
        if not result.returncode and not self.ready:
            raise RuntimeError("The hosted app did not register for foreground access")
        return result.returncode


@contextmanager
def launch(folder, platform):
    # Take the identity lock first so another iPhone launch waits without
    # keeping a Mac test out of the foreground.
    if platform == "mac":
        yield
    elif platform == "iphone":
        with (folder / "bae-iphone.lock").open("a") as iphone:
            lock(iphone)
            yield
    else:
        raise ValueError(f"The runner does not recognize the hosted app {platform}")


def run(folder, platform, command):
    with launch(folder, platform):
        with (folder / "bae-foreground.lock").open("a") as file, socket.socket() as listener:
            return Foreground(listener, file).run(command)


if __name__ == "__main__":
    # TEST_TMPDIR and TMPDIR belong to one Bazel action.
    user_temp = subprocess.check_output(["/usr/bin/getconf", "DARWIN_USER_TEMP_DIR"], text=True).strip()
    sys.exit(run(Path(user_temp), sys.argv[1], sys.argv[2:]))
