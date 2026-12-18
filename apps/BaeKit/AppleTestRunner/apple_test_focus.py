"""Give hosted Apple tests turns in the foreground of this Mac."""

from contextlib import contextmanager, ExitStack
import fcntl
import os
from pathlib import Path
import secrets
from select import select
import signal
import socket
import subprocess
import sys
import threading
from time import monotonic


def lock(file):
    fcntl.flock(file, fcntl.LOCK_EX)


class HostExited(Exception):
    """The host did not finish the test bundle."""


@contextmanager
def earlier_requests(folder):
    """Register in order. A request keeps a pipe writer open until it leaves.

    Readers see EOF when the writer exits, even on a crash. Keep a reader
    for each predecessor so a cancelled waiter cannot let its successors
    pass a request that preceded it. The directory lock protects membership,
    not the wait or foreground use.
    """
    folder.mkdir(mode=0o700, exist_ok=True)
    with ExitStack() as handles, (folder / "entry").open("a") as gate:
        def keep(path, mode):
            fd = os.open(path, mode | os.O_NONBLOCK)
            handles.callback(os.close, fd)
            return fd

        lock(gate)
        earlier = set()
        for name in os.listdir(folder):
            if not name.endswith(".turn"):
                continue
            path = folder / name
            fd = os.open(path, os.O_RDONLY | os.O_NONBLOCK)
            reader = handles.enter_context(os.fdopen(fd, "rb", buffering=0))
            data = reader.read(1)
            if data is None:  # Would block: the request still has a writer.
                earlier.add(fd)
            elif data:
                raise RuntimeError(f"The foreground pipe {path} contained data.")
            else:
                # An exited runner left its name behind.
                reader.close()
                path.unlink()

        ticket = folder / (secrets.token_hex(16) + ".turn")
        os.mkfifo(ticket, 0o600)
        try:
            keep(ticket, os.O_RDONLY)
            keep(ticket, os.O_WRONLY)
            fcntl.flock(gate, fcntl.LOCK_UN)
            yield earlier
        finally:
            lock(gate)
            ticket.unlink()


class Turn:
    """One launch or test request, from joining the queue through release."""

    def __init__(self, file, kind):
        self.file = file
        self.kind = kind
        self.started = monotonic()
        self.acquired = None
        self.resources = ExitStack()

    def acquire(self, watch):
        folder = Path(self.file.name).parent / "bae-foreground"
        ahead = self.resources.enter_context(earlier_requests(folder))
        if ahead:
            print(f"Foreground {self.kind} queued behind {len(ahead)}", flush=True)
        while ahead:
            ready, _, _ = select([*ahead, *watch], [], [])
            if not ahead.issuperset(ready):
                raise HostExited("The hosted app exited while waiting for the foreground.")
            ahead.difference_update(ready)
        # A runner from another checkout can hold the foreground lock
        # directly. Keep listening for an existing host's disconnect.
        if not watch:
            lock(self.file)
        else:
            while True:
                try:
                    fcntl.flock(self.file, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    break
                except BlockingIOError:
                    if select(watch, [], [], 0.05)[0]:
                        raise HostExited("The hosted app exited while waiting for the foreground.")
        self.resources.callback(fcntl.flock, self.file, fcntl.LOCK_UN)
        self.acquired = monotonic()

    def release(self, interrupted):
        end = monotonic()
        self.resources.close()
        acquired = self.acquired or end
        note = " interrupted" if interrupted else ""
        print(
            f"Foreground {self.kind} waited {acquired - self.started:.3f}s, "
            f"held {end - acquired:.3f}s{note}",
            flush=True,
        )


def signal_group(process, sig):
    try:
        os.killpg(process.pid, sig)
    except ProcessLookupError:
        pass


def stop_command(process, output_done):
    # Give Xcode time to finish its result bundle and let its runner tear down.
    # A cancelled Mac run took Xcode about 40 seconds.
    signal_group(process, signal.SIGINT)
    output_done.wait(60)
    # The shell can exit before a descendant that ignored the interrupt.
    signal_group(process, signal.SIGKILL)
    process.wait()


class Foreground:
    """The host registers once and asks for a turn for each window test."""

    def __init__(self, listener, file):
        self.listener = listener
        self.file = file
        self.token = secrets.token_hex(16)
        self.turn = None

    def accept(self, exited):
        token = (self.token + "\n").encode()
        while self.listener in select([self.listener, exited], [], [])[0]:
            client, _ = self.listener.accept()
            try:
                client.settimeout(5)
                with client.makefile("rb") as stream:
                    if stream.readline(len(token) + 1) == token:
                        client.settimeout(None)
                        return client
            except (ConnectionError, socket.timeout):
                client.close()
                continue
            client.close()
        return None

    def take_turn(self, kind, *watch):
        self.turn = Turn(self.file, kind)
        try:
            self.turn.acquire(watch)
        except BaseException:
            self.release(interrupted=True)
            raise

    def release(self, interrupted=False):
        turn, self.turn = self.turn, None
        if turn is not None:
            turn.release(interrupted)

    @staticmethod
    def read(client, exited):
        ready, _, _ = select([client, exited], [], [])
        if client in ready:
            byte = client.recv(1)
            if byte:
                return byte
        raise HostExited("The hosted app exited before its test bundle finished.")

    def serve(self, exited):
        client = self.accept(exited)
        if client is None:
            return False
        with client:
            # An Xcode command may start a replacement before it handles
            # cancellation. No replacement can register or start tests.
            self.listener.close()
            client.sendall(b"L")
            if self.read(client, exited) != b"P":
                raise HostExited("The app sent an invalid foreground registration.")
            self.release()
            client.sendall(b"R")
            while True:
                request = self.read(client, exited)
                if request == b"E":
                    client.sendall(b"E")
                    return True
                if request != b"A":
                    raise HostExited("The app sent an invalid foreground request.")
                self.take_turn("case", client, exited)
                client.sendall(b"F")
                # Keep this lock if the process dies or the protocol fails.
                if self.read(client, exited) != b"D":
                    raise HostExited("The app sent an invalid foreground release.")
                self.release()
                client.sendall(b"D")

    def run(self, command):
        try:
            self.take_turn("launch")
            return self.run_command(command)
        finally:
            self.release(interrupted=True)

    def run_command(self, command):
        self.listener.bind(("127.0.0.1", 0))
        self.listener.listen()
        port = self.listener.getsockname()[1]
        exited, notify = socket.socketpair()
        with exited, notify, subprocess.Popen(
            command,
            env=dict(os.environ, TEST_RUNNER_BAE_FOREGROUND=f"{port}:{self.token}"),
            start_new_session=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
        ) as process:
            output_done = threading.Event()

            def wait_for_command():
                process.wait()
                notify.shutdown(socket.SHUT_WR)

            def forward_output():
                try:
                    while data := process.stdout.read1(65536):
                        sys.stdout.buffer.write(data)
                        sys.stdout.buffer.flush()
                finally:
                    output_done.set()

            waiter = threading.Thread(target=wait_for_command)
            output = threading.Thread(target=forward_output)
            waiter.start()
            output.start()
            try:
                finished = self.serve(exited)
                status = process.wait()
                if not finished and not status:
                    raise HostExited("The hosted app did not register for foreground access.")
                return status
            except (HostExited, OSError) as error:
                print(error, file=sys.stderr, flush=True)
                stop_command(process, output_done)
                return process.returncode or 1
            except BaseException:
                stop_command(process, output_done)
                raise
            finally:
                waiter.join()
                output.join()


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


def terminate(signum, _frame):
    raise KeyboardInterrupt(f"The test runner received signal {signum}.")


if __name__ == "__main__":
    # The Bazel runner's wrapper has the run ignore SIGTERM and stops it with
    # SIGINT, and Xcode inherits the ignored SIGTERM through this script.
    if signal.getsignal(signal.SIGTERM) is not signal.SIG_IGN:
        signal.signal(signal.SIGTERM, terminate)
    # TEST_TMPDIR and TMPDIR belong to one Bazel action.
    user_temp = subprocess.check_output(["/usr/bin/getconf", "DARWIN_USER_TEMP_DIR"], text=True).strip()
    try:
        sys.exit(run(Path(user_temp), sys.argv[1], sys.argv[2:]))
    except KeyboardInterrupt:
        sys.exit(130)
