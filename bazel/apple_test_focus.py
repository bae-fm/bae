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
    """One runner per launch. Runners in the same login share the file lock.

    The sandboxed iPhone app cannot open the Mac's lock file. A connection
    to its own runner lasts from setup through teardown. A process exit
    closes the connection, including when Xcode stops a test that timed out.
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
                    self.handle(client)
        except OSError as error:
            self.error = error
            self.listener.close()

    def handle(self, client):
        with client.makefile("rb") as stream:
            client.settimeout(5)
            if stream.readline(34) != (self.token + "\n").encode():
                return
            client.settimeout(None)
            if not self.ready:
                # Xcode can activate the app before a test gets control.
                fcntl.flock(self.file, fcntl.LOCK_UN)
                self.ready = True
                client.sendall(b"R")
                return
            lock(self.file)
            try:
                client.sendall(b"F")
                stream.read(1)
            finally:
                fcntl.flock(self.file, fcntl.LOCK_UN)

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
