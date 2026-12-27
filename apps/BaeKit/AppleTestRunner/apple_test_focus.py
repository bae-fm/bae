"""Give Apple tests turns in the foreground of this Mac.

A hosted iPhone run takes a turn for its launch, since macOS activates the
iPhone app as it launches; a hosted Mac run takes none, since its test host
launches as a background-only app, which macOS never activates, until a launch
of the host's build has registered on this Mac: macOS scans the build at its
first launch and shows a window that takes the Mac's key focus while it scans
(apple_test_host.py). A hosted run
takes a turn for each case that asks. A UI test
run, whose runner drives the Mac's mouse and keyboard from outside the app,
holds one turn for its whole run. A run's time limit counts its own work: its
launch and its cases, while they hold a turn or need none. The time a run waits
for another run's turn does not count. Bazel's timeout of these targets is a
ceiling above that limit (`apple_test_runner.bzl`).

A Mac runs one copy of an iPhone app for each bundle ID, and starting a second
closes the first. So a hosted iPhone run also holds this Mac's lock of its
host's bundle ID from before its launch until it ends, and runs of different
bundle IDs run at the same time.

A hosted app that crashes sends the runner the signal and the crashed thread's
stack (`HostForeground.swift`), which the run prints. A hosted app registers
with its process id, and before the runner stops a run that passed a limit it
samples that process and prints what each of its threads was doing.
"""

from contextlib import contextmanager, ExitStack
import fcntl
import os
from pathlib import Path
from platform import node
import re
import secrets
from select import select
import signal
import socket
import subprocess
import sys
import threading
from time import monotonic


# How long a hosted run's launch or case turn may hold the foreground. A hosted
# wait fails after 45 s, so a case's turn held longer has hung. An iPhone
# launch's turn lasts from Xcode's start until the app registers, at most 14 s
# in CI's runs, so a launch's turn held longer has hung too. A run whose turn hangs fails
# itself, and the runs waiting behind it go on. XCTest's minute per case would
# count a case's waits for these turns, so the Mac's hosted runs leave it off
# (bazel/macos/tests.bzl). A UI test run's turn lasts its whole run, so the
# run's own-time limit bounds that turn instead.
HOLD_LIMIT = 90.0

# The variable that gives a run its own-time limit in seconds
# (`apple_test_runner.bzl`).
OWN_LIMIT_VARIABLE = "BAE_OWN_TIME_LIMIT_SECONDS"

# The variable that names the bundle ID of a hosted iPhone run's host
# (apps/bae-ios/bae/BUILD.bazel).
BUNDLE_ID_VARIABLE = "BAE_HOSTED_BUNDLE_ID"

# The variable that multiplies both limits on a Mac slower than those they were
# set on, such as GitHub's (.github/workflows/test-macos.yml).
LIMIT_SCALE_VARIABLE = "BAE_TIME_LIMIT_SCALE"

# How long the runner reads a crash report, and how much of it. The crashed
# app's connection closes once its process ends.
REPORT_SECONDS = 5.0
REPORT_BYTES = 256 * 1024

# What samples the hosted app of a run that passed a limit, given its process id
# and how many seconds to sample it, and how long the sample may take.
SAMPLE = ("/usr/bin/sample",)
SAMPLE_SECONDS = 20.0


def lock(file):
    fcntl.flock(file, fcntl.LOCK_EX)


class HostExited(Exception):
    """The host did not finish the test bundle."""


def receive(client, size):
    """What the app sent, or nothing once its connection closed. A process that
    ends with unread data resets its connection instead of closing it."""
    try:
        return client.recv(size)
    except ConnectionResetError:
        return b""


def readable(stack):
    """`stack` with Swift's names made readable, or as it came when
    swift-demangle fails."""
    try:
        return subprocess.run(["xcrun", "swift-demangle"], input=stack, capture_output=True, check=True).stdout
    except (OSError, subprocess.CalledProcessError) as error:
        print(f"The runner could not make Swift's names readable: {error}", file=sys.stderr, flush=True)
        return stack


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
    """One launch, case or UI test run's request, from joining the queue
    through release.

    While it holds the foreground, the turn names its holder in the queue's
    folder, so that a run waiting behind it can say what it waited for.
    """

    def __init__(self, file, kind, holder, clock):
        self.file = file
        self.kind = kind
        self.holder = holder
        self.clock = clock
        self.started = clock()
        self.acquired = None
        self.waited_behind = []
        self.resources = ExitStack()

    def acquire(self, watch):
        """Waits for the foreground and returns True. Returns False, without
        it, once a reader of `watch` can be read: the host sent something or
        left."""
        folder = Path(self.file.name).parent / "bae-foreground"
        ahead = self.resources.enter_context(earlier_requests(folder))
        if ahead:
            holder = read_holder(folder)
            self.note_holder(holder)
            held = f": {holder} holds the foreground" if holder else ""
            print(f"Foreground {self.kind} queued behind {len(ahead)}{held}", flush=True)
        while ahead:
            ready, _, _ = select([*ahead, *watch], [], [])
            if not ahead.issuperset(ready):
                return False
            ahead.difference_update(ready)
            self.note_holder(read_holder(folder))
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
                        return False
        self.resources.callback(fcntl.flock, self.file, fcntl.LOCK_UN)
        # Registered after the unlock, so it runs first: the name goes before
        # the next holder can take the lock and write its own.
        self.resources.callback(write_holder(folder, f"{self.holder} ({self.kind})"))
        self.acquired = self.clock()
        return True

    def note_holder(self, holder):
        if holder and holder not in self.waited_behind:
            self.waited_behind.append(holder)

    def waited(self):
        return (self.acquired or self.clock()) - self.started

    def held(self):
        return 0.0 if self.acquired is None else self.clock() - self.acquired

    def release(self, interrupted):
        end = self.clock()
        self.resources.close()
        acquired = self.acquired or end
        note = " interrupted" if interrupted else ""
        behind = f" behind {', '.join(self.waited_behind)}" if self.waited_behind else ""
        print(
            f"Foreground {self.kind} waited {acquired - self.started:.3f}s{behind}, "
            f"held {end - acquired:.3f}s{note}",
            flush=True,
        )


def write_holder(folder, holder):
    """Name the turn's holder in `folder`, and return what removes the name."""
    path = folder / "holder"
    pending = folder / f".holder-{secrets.token_hex(8)}"
    pending.write_text(holder, encoding="utf-8")
    pending.replace(path)

    def remove():
        try:
            if path.read_text(encoding="utf-8") == holder:
                path.unlink()
        except FileNotFoundError:
            pass

    return remove


def read_holder(folder):
    try:
        return (folder / "holder").read_text(encoding="utf-8") or None
    except FileNotFoundError:
        return None


class OverLimit(Exception):
    """The run passed its own-time limit, or a turn held the foreground too long."""


class OwnTime:
    """The time a run spent on its own work: from its start, less the time
    its launch and its cases waited for another run's foreground turn. Each
    time of the run comes from `clock`, which a test replaces."""

    def __init__(self, limit, clock, repetitions=1):
        self.limit = limit
        self.repetitions = repetitions
        self.clock = clock
        self.started = clock()
        self.waited = 0.0

    def spent(self):
        return self.clock() - self.started - self.waited

    def remaining(self):
        return None if self.limit is None else self.limit - self.spent()

    def describe_limit(self):
        """The limit in seconds, with its share for each repetition when the
        run repeats its cases."""
        text = f"{self.limit:g}s"
        if self.repetitions > 1:
            text += f" ({self.limit / self.repetitions:g}s for each of {self.repetitions} repetitions)"
        return text


def repetitions(command):
    """How many times `command` runs its cases: the value after
    `-test-iterations`, or 1 when it has none."""
    for flag, count in zip(command, command[1:]):
        if flag == "-test-iterations":
            return max(int(count), 1)
    return 1


def signal_group(process, sig):
    try:
        os.killpg(process.pid, sig)
    # macOS answers EPERM for a group whose processes have all exited and wait
    # for their parent to collect them.
    except (ProcessLookupError, PermissionError):
        pass


def stop_command(process, output_done):
    # Give Xcode time to finish its result bundle and let its runner tear down.
    # A cancelled Mac run took Xcode about 40 seconds.
    signal_group(process, signal.SIGINT)
    output_done.wait(60)
    # The shell can exit before a descendant that ignored the interrupt.
    signal_group(process, signal.SIGKILL)
    process.wait()


# What starts a case in Xcode's output: an XCTest case, then a Swift Testing one.
CASE_STARTED = re.compile(
    r"Test Case '-\[(?:\w+\.)?(\S+) (\S+)\]' started|\u25c7 Test (.+?) started\."
)


class Foreground:
    """The host registers once and asks for a turn for each window test, or a
    UI test run holds one turn throughout.

    The run fails itself when its own time passes `own.limit`, and when one of
    its turns holds the foreground past `hold_limit`, if it has one.
    """

    def __init__(self, listener, file, own, target, hold_limit=HOLD_LIMIT, launched=None, sample=SAMPLE):
        self.listener = listener
        # The file that says a launch of the Mac test host's build registered
        # on this Mac, which the first registration writes.
        self.launched = launched
        self.file = file
        self.own = own
        self.target = target
        self.hold_limit = hold_limit
        self.sample = sample
        # The hosted app's process id, once it registers.
        self.host_pid = None
        self.token = secrets.token_hex(16)
        self.turn = None
        self.case = None

    def holder(self):
        return f"{self.target}, {self.case}" if self.case else self.target

    def time_left(self):
        """Seconds until the run's own time or the held turn passes its limit,
        or None when neither has one."""
        limits = []
        remaining = self.own.remaining()
        if remaining is not None:
            limits.append(remaining)
        if self.hold_limit is not None and self.turn is not None and self.turn.acquired is not None:
            limits.append(self.hold_limit - self.turn.held())
        return max(min(limits), 0.0) if limits else None

    def over_limit(self):
        doing = f" during {self.case}" if self.case else ""
        turn = self.turn
        if (
            self.hold_limit is not None
            and turn is not None
            and turn.acquired is not None
            and turn.held() >= self.hold_limit
        ):
            return OverLimit(
                f"The {turn.kind} turn{doing} held the foreground for {turn.held():.0f}s, "
                f"more than a turn may take ({self.hold_limit:g}s), so the runner ends "
                "the run and the runs waiting behind it go on."
            )
        return OverLimit(
            f"The run spent {self.own.spent():.0f}s on its own work, its limit of "
            f"{self.own.describe_limit()}, and ended{doing}. It also waited "
            f"{self.own.waited:.0f}s for other runs' foreground turns, which the "
            "limit does not count."
        )

    def ready(self, readers):
        """The readers of `readers` that can be read, waiting at most until a
        limit passes by the run's clock."""
        while True:
            left = self.time_left()
            if left == 0.0:
                raise self.over_limit()
            ready, _, _ = select(readers, [], [], left)
            if ready:
                return ready

    def accept(self, exited):
        token = (self.token + "\n").encode()
        while self.listener in self.ready([self.listener, exited]):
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
        turn = self.turn = Turn(self.file, kind, self.holder(), self.own.clock)
        try:
            acquired = turn.acquire(watch)
        except BaseException:
            self.release(interrupted=True)
            raise
        finally:
            self.own.waited += turn.waited()
        if not acquired:
            # The runs behind this one go on while the runner reads why.
            self.release(interrupted=True)
            self.read(*watch, "while waiting for the foreground")
            raise HostExited("The app sent an invalid foreground request.")

    def release(self, interrupted=False):
        turn, self.turn = self.turn, None
        if turn is not None:
            turn.release(interrupted)

    def read(self, client, exited, moment="before its test bundle finished"):
        """The next byte the app sends. An app that crashed or left instead
        raises HostExited, which says why, and `moment` when it sent no
        reason."""
        if client in self.ready([client, exited]):
            byte = receive(client, 1)
            if byte == b"C":
                raise HostExited(self.crash(client))
            if byte:
                return byte
        raise HostExited(
            f"The hosted app exited {moment}. It sent no reason. {self.last_case()} "
            f"macOS may have a crash report in ~/Library/Logs/DiagnosticReports on {node()}."
        )

    def read_process_id(self, client, exited):
        """The process id that ends the app's registration, on a line."""
        digits = b""
        while (byte := self.read(client, exited)) != b"\n":
            if not byte.isdigit():
                raise HostExited("The app sent an invalid foreground registration.")
            digits += byte
        if not digits:
            raise HostExited("The app registered with no process id.")
        return int(digits)

    def sample_host(self):
        """Prints what each thread of the hosted app is doing, which says where
        a run that passed a limit was."""
        try:
            report = subprocess.run(
                [*self.sample, str(self.host_pid), "1"],
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                timeout=SAMPLE_SECONDS,
                check=True,
            ).stdout
        except (OSError, subprocess.SubprocessError) as error:
            print(f"The runner could not sample the hosted app: {error}", file=sys.stderr, flush=True)
            # What a sample that failed printed says why it did.
            report = getattr(error, "output", None) or b""
        print(report.decode("utf-8", errors="replace"), file=sys.stderr, flush=True)

    def last_case(self):
        return f"The last case to start was {self.case}." if self.case else "No case had started."

    def crash(self, client):
        """What the run says of the app's crash. The app's report follows its
        `C`: the signal's number on a line, then the crashed thread's stack."""
        deadline = self.own.clock() + REPORT_SECONDS
        report = bytearray()
        while len(report) < REPORT_BYTES:
            left = deadline - self.own.clock()
            if left <= 0:
                break
            if select([client], [], [], left)[0]:
                data = receive(client, REPORT_BYTES - len(report))
                if not data:
                    break
                report += data
        number, _, stack = bytes(report).partition(b"\n")
        return (
            f"The hosted app crashed with {signal.Signals(int(number)).name} on {node()}. "
            f"{self.last_case()} The crashed thread's stack:\n"
            f"{readable(stack).decode('utf-8', errors='replace')}"
        )

    def serve(self, exited):
        client = self.accept(exited)
        if client is None:
            return False
        with client:
            # An Xcode command may start a replacement before it handles
            # cancellation. No replacement can register or start tests.
            self.listener.close()
            client.sendall(b"L")
            registration = self.read(client, exited)
            if registration == b"X":
                with client.makefile("rb") as stream:
                    reason = stream.readline().decode("utf-8", errors="replace").strip()
                raise HostExited(f"The hosted app could not start the tests. {reason}")
            if registration != b"P":
                raise HostExited("The app sent an invalid foreground registration.")
            self.host_pid = self.read_process_id(client, exited)
            if self.launched is not None:
                self.launched.touch()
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

    def run(self, command, hosted, needs_launch_turn):
        """Runs `command`: a hosted app's run, whose launch takes a turn when
        `needs_launch_turn` says so and whose host asks for a turn for each
        case, or, with `hosted` false, a UI test run, which holds one turn until
        its command ends. A launch asks `needs_launch_turn` again once it has
        its turn, and gives the turn back before its command starts when a run
        it waited behind left it needing none."""
        try:
            if not hosted:
                self.take_turn("run")
            elif needs_launch_turn():
                self.take_turn("launch")
                if not needs_launch_turn():
                    self.release()
            return self.run_command(command, hosted)
        finally:
            self.release(interrupted=True)

    def note_case(self, line):
        started = CASE_STARTED.search(line.decode("utf-8", errors="replace"))
        if started:
            test_class, test, swift_testing = started.groups()
            self.case = swift_testing or f"{test_class}/{test}"

    def wait_for_exit(self, process):
        while True:
            left = self.time_left()
            if left == 0.0:
                raise self.over_limit()
            try:
                return process.wait(timeout=left)
            except subprocess.TimeoutExpired:
                continue

    def run_command(self, command, hosted):
        env = dict(os.environ)
        if hosted:
            self.listener.bind(("127.0.0.1", 0))
            self.listener.listen()
            port = self.listener.getsockname()[1]
            env["TEST_RUNNER_BAE_FOREGROUND"] = f"{port}:{self.token}"
        exited, notify = socket.socketpair()
        with exited, notify, subprocess.Popen(
            command,
            env=env,
            start_new_session=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
        ) as process:
            output_done = threading.Event()

            def wait_for_command():
                process.wait()
                notify.shutdown(socket.SHUT_WR)

            def forward_output():
                pending = b""
                try:
                    while data := process.stdout.read1(65536):
                        sys.stdout.buffer.write(data)
                        sys.stdout.buffer.flush()
                        *lines, pending = (pending + data).split(b"\n")
                        for line in lines:
                            self.note_case(line)
                        pending = pending[-65536:]
                finally:
                    output_done.set()

            waiter = threading.Thread(target=wait_for_command)
            output = threading.Thread(target=forward_output)
            waiter.start()
            output.start()
            try:
                if not hosted:
                    status = self.wait_for_exit(process)
                    self.release()
                    return status
                finished = self.serve(exited)
                status = self.wait_for_exit(process)
                if not finished and not status:
                    raise HostExited("The hosted app did not register for foreground access.")
                return status
            except (HostExited, OverLimit, OSError) as error:
                print(error, file=sys.stderr, flush=True)
                # A UI test run's app registers no id, so it gets no sample.
                if isinstance(error, OverLimit) and self.host_pid is not None:
                    self.sample_host()
                stop_command(process, output_done)
                return process.returncode or 1
            except BaseException:
                stop_command(process, output_done)
                raise
            finally:
                waiter.join()
                output.join()


@contextmanager
def launch(folder, platform, own, bundle_id):
    # Take the identity lock first so another iPhone launch of the same bundle
    # ID waits without keeping a Mac test out of the foreground.
    if platform in ("mac", "ui"):
        yield
    elif platform == "iphone":
        if not bundle_id:
            raise ValueError("An iPhone run holds the lock of its host's bundle ID, so it needs that ID.")
        with (folder / f"bae-iphone-{bundle_id}.lock").open("a") as iphone:
            started = own.clock()
            lock(iphone)
            own.waited += own.clock() - started
            yield
    else:
        raise ValueError(f"The runner runs a mac, iphone or ui run, not {platform}")


def run(
    folder,
    platform,
    command,
    target,
    own_limit=None,
    hold_limit=HOLD_LIMIT,
    clock=monotonic,
    launched=None,
    sample=SAMPLE,
    bundle_id=None,
):
    """Runs `command` with foreground turns, naming the run `target` to the
    runs that wait behind its turns. `platform` is the hosted app, "mac" or
    "iphone", whose launch and case turns `hold_limit` bounds, or "ui" for a UI
    test run, which holds one turn throughout, so `own_limit` bounds the turn.
    A Mac run's launch takes no turn once `launched`, the file that says a
    launch of the test host's build registered on this Mac, exists: its test
    host launches as a background-only app, which macOS never activates. A
    launch that waited for its turn while the file appeared gives the turn back
    as soon as it gets it.
    `own_limit` is the limit of one repetition: a command that repeats its
    cases with `-test-iterations N` gets N times it. `sample` is the command
    that samples the hosted app of a run that passed a limit. `bundle_id` is
    the bundle ID of an "iphone" run's host."""
    hosted = platform != "ui"
    if not hosted:
        if own_limit is None:
            raise ValueError("A UI test run holds its turn for its whole run, so it needs an own-time limit.")
        hold_limit = None
    own = OwnTime(
        None if own_limit is None else own_limit * repetitions(command), clock, repetitions(command)
    )

    def needs_launch_turn():
        return platform == "iphone" or (platform == "mac" and launched is not None and not launched.exists())

    try:
        with launch(folder, platform, own, bundle_id):
            with (folder / "bae-foreground.lock").open("a") as file, socket.socket() as listener:
                foreground = Foreground(listener, file, own, target, hold_limit, launched, sample)
                return foreground.run(command, hosted, needs_launch_turn)
    finally:
        limit = f" of its limit of {own.describe_limit()}" if own.limit is not None else ""
        print(
            f"The run spent {own.spent():.1f}s{limit} on its own work and waited "
            f"{own.waited:.1f}s for other runs' foreground turns.",
            flush=True,
        )


def terminate(signum, _frame):
    raise KeyboardInterrupt(f"The test runner received signal {signum}.")


if __name__ == "__main__":
    # The Bazel runner's wrapper has the run ignore SIGTERM and stops it with
    # SIGINT, and Xcode inherits the ignored SIGTERM through this script.
    if signal.getsignal(signal.SIGTERM) is not signal.SIG_IGN:
        signal.signal(signal.SIGTERM, terminate)
    # TEST_TMPDIR and TMPDIR belong to one Bazel action.
    user_temp = subprocess.check_output(["/usr/bin/getconf", "DARWIN_USER_TEMP_DIR"], text=True).strip()
    scale = float(os.environ.get(LIMIT_SCALE_VARIABLE, "1"))
    own_limit = os.environ.get(OWN_LIMIT_VARIABLE)
    target = os.environ.get("TEST_TARGET") or f"a run in {os.getcwd()}"
    # A Mac test's host placement names the file (apple_test_host.py).
    launched = os.environ.get("TEST_HOST_LAUNCHED")
    bundle_id = os.environ.get(BUNDLE_ID_VARIABLE)
    try:
        sys.exit(
            run(
                Path(user_temp),
                sys.argv[1],
                sys.argv[2:],
                target,
                float(own_limit) * scale if own_limit else None,
                HOLD_LIMIT * scale,
                launched=Path(launched) if launched else None,
                bundle_id=bundle_id,
            )
        )
    except KeyboardInterrupt:
        sys.exit(130)
