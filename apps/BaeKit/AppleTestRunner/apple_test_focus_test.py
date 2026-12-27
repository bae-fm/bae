"""Check foreground turns through the hosted runner's launch boundary."""

from contextlib import redirect_stderr, redirect_stdout
import fcntl
import io
import os
from pathlib import Path
from platform import node
from select import select
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import unittest

from apple_test_focus import (
    HOLD_LIMIT,
    REPORT_SECONDS,
    Foreground,
    HostExited,
    OverLimit,
    OwnTime,
    Turn,
    repetitions,
    run,
)


# The name each run of these tests gives the runs that wait behind its turns.
RUN_NAME = "a test's run"

# The bundle ID of the iPhone runs' host, and this Mac's lock of it.
BUNDLE_ID = "fm.bae.test-host"
IPHONE_LOCK = f"bae-iphone-{BUNDLE_ID}.lock"

# What a host that crashed sends: a SIGSEGV and two frames of its stack.
CRASH_REPORT = b"C11\nframe one\nframe two\n"


def take(file):
    fcntl.flock(file, fcntl.LOCK_EX | fcntl.LOCK_NB)


class ManualClock:
    """A clock that moves only when the test advances it, and notes each
    reading."""

    def __init__(self):
        self.now = 0.0
        self.read = threading.Event()

    def __call__(self):
        self.read.set()
        return self.now


class OpenConnection:
    """The runner's end of a connection that its host leaves open, where each
    read of what the host sent takes the runner's whole wait for a crash
    report."""

    def __init__(self, end, clock):
        self.end = end
        self.clock = clock

    def fileno(self):
        return self.end.fileno()

    def recv(self, size):
        data = self.end.recv(size)
        self.clock.now += REPORT_SECONDS
        return data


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
        client.sendall(registration())
        self.check.assertEqual(client.recv(1), b"R")

    def assert_busy(self, file):
        with self.check.assertRaises(BlockingIOError):
            take(file)

    def assert_free(self, file):
        take(file)
        fcntl.flock(file, fcntl.LOCK_UN)

    def cases(self, launch_turn):
        """Two cases' turns, after a launch that holds a turn while it
        registers when `launch_turn` says so, and leaves the foreground free
        otherwise."""
        launching = self.assert_busy if launch_turn else self.assert_free
        with (self.folder / "bae-foreground.lock").open("a") as peer:
            launching(peer)
            with self.connect("wrong") as stranger:
                self.check.assertEqual(stranger.recv(1), b"")
            with self.connect() as host:
                self.check.assertEqual(host.recv(1), b"L")
                launching(peer)
                host.sendall(registration())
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

    def stuck(self):
        """Registers, then holds a case's turn until the runner stops it."""
        try:
            with self.connect() as host:
                self.begin(host)
                host.sendall(b"A")
                self.check.assertEqual(host.recv(1), b"F")
                signal.pause()
        except KeyboardInterrupt:
            print("The command was stopped.", flush=True)
            sys.exit(3)

    def register_with_no_id(self):
        with self.connect() as host:
            self.check.assertEqual(host.recv(1), b"L")
            host.sendall(b"P\n")
            self.check.assertEqual(host.recv(1), b"")

    def fail_setup(self):
        with self.connect() as host:
            self.check.assertEqual(host.recv(1), b"L")
            host.sendall("XNo display “4”.\n".encode())

    def crash(self):
        with (self.folder / "bae-foreground.lock").open("a") as peer, (
            self.folder / IPHONE_LOCK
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


def registration():
    """What a host sends to register: `P` and its process id on a line."""
    return f"P{os.getpid()}\n".encode()


def sampled_by(script):
    """A command that samples as `script` does, given the process id and the
    seconds."""
    return (sys.executable, "-c", script)


class ForegroundTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.path = Path(folder.name)

    def launch(self, case, platform="mac", own_limit=None, hold_limit=HOLD_LIMIT, **options):
        command = [sys.executable, __file__, "child", str(self.path), case]
        with (self.path / "command.log").open("w+") as log, redirect_stdout(log), redirect_stderr(log):
            options.setdefault("bundle_id", BUNDLE_ID)
            status = run(self.path, platform, command, RUN_NAME, own_limit, hold_limit, **options)
            log.seek(0)
            return status, log.read()

    def assert_available(self, name):
        with (self.path / name).open("a") as file:
            take(file)

    def runner(self, own_limit=None, hold_limit=None, platform="mac", launched=None, bundle_id=BUNDLE_ID):
        limits = [str(own_limit or ""), str(hold_limit or "")]
        process = subprocess.Popen(
            [sys.executable, __file__, "runner", str(self.path), *limits, platform, str(launched or ""), bundle_id],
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
        return self.connect_host(self.notice(process, "host "))

    def connect_host(self, address_notice):
        port, token = address_notice.split()[1].split(":")
        client = socket.create_connection(("127.0.0.1", int(port)), timeout=5)
        self.addCleanup(client.close)
        client.sendall((token + "\n").encode())
        self.assertEqual(client.recv(1), b"L")
        self.exchange(client, registration(), b"R")
        return client

    def exchange(self, client, request, reply):
        client.sendall(request)
        self.assertEqual(client.recv(1), reply)

    def forwarded(self, process, line):
        """Has `process`'s command print `line`, and waits until the runner
        forwards it."""
        process.stdin.write(f"{line}\n".encode())
        self.notice(process, line)

    def crash_output(self, process, client, sent):
        """What `process` prints once its host sends `sent` and exits."""
        client.sendall(sent)
        client.close()
        output = process.stdout.read().decode()
        self.assertNotEqual(process.wait(timeout=5), 0, output)
        return output

    def assert_crash(self, output):
        self.assertIn(f"crashed with SIGSEGV on {node()}.", output)
        self.assertIn("frame one\nframe two\n", output)

    def test_a_crash_during_a_case_prints_its_signal_case_mac_and_stack(self):
        process = self.runner()
        host = self.register(process)
        self.exchange(host, b"A", b"F")
        self.forwarded(process, "Test Case '-[baeAppTests.GridTests testScroll]' started.")
        # The runner noted the case once it forwards a later line.
        self.forwarded(process, "The case runs.")
        output = self.crash_output(process, host, CRASH_REPORT)
        self.assert_crash(output)
        self.assertIn("The last case to start was GridTests/testScroll.", output)
        self.assert_available("bae-foreground.lock")

    def test_a_crash_before_registration_ends_prints_its_stack(self):
        process = self.runner()
        port, token = self.notice(process, "host ").split()[1].split(":")
        with socket.create_connection(("127.0.0.1", int(port)), timeout=5) as host:
            host.sendall((token + "\n").encode())
            self.assertEqual(host.recv(1), b"L")
            output = self.crash_output(process, host, CRASH_REPORT)
        self.assert_crash(output)
        self.assertIn("No case had started.", output)

    def test_a_crash_while_waiting_for_a_turn_prints_its_stack(self):
        owner, process, waiting = self.waiting_case()
        self.assert_crash(self.crash_output(process, waiting, CRASH_REPORT))
        self.exchange(owner, b"D", b"D")
        self.exchange(owner, b"E", b"E")

    def test_a_host_that_exits_with_no_reason_names_where_a_report_may_be(self):
        process = self.runner()
        host = self.register(process)
        self.exchange(host, b"A", b"F")
        output = self.crash_output(process, host, b"")
        self.assertIn("It sent no reason.", output)
        self.assertIn(f"~/Library/Logs/DiagnosticReports on {node()}.", output)

    def test_the_runner_stops_reading_a_crash_report_at_its_time_limit(self):
        clock = ManualClock()
        host, end = socket.socketpair()
        exited, command = socket.socketpair()
        for opened in (host, end, exited, command):
            self.addCleanup(opened.close)
        host.sendall(CRASH_REPORT)
        with (self.path / "bae-foreground.lock").open("a") as file, socket.socket() as listener:
            foreground = Foreground(listener, file, OwnTime(None, clock), RUN_NAME)
            with self.assertRaises(HostExited) as crashed:
                foreground.read(OpenConnection(end, clock), exited)
        self.assert_crash(str(crashed.exception))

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
        later = self.runner(platform="iphone")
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
        later = self.runner(platform="iphone")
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
        killed = self.runner(platform="iphone")
        self.notice(killed, "Foreground launch queued")
        killed.kill()
        killed.wait(timeout=5)
        later = self.runner(platform="iphone")
        self.assertEqual(
            self.notice(later, "Foreground launch queued"),
            f"Foreground launch queued behind 1: {RUN_NAME} (case) holds the foreground",
        )
        self.exchange(owner, b"D", b"D")
        last = self.register(later)
        for client in (owner, last):
            self.exchange(client, b"E", b"E")
        self.assertEqual(list((self.path / "bae-foreground").glob("*.turn")), [])

    def test_an_iphone_run_waits_for_no_run_of_another_bundle_id(self):
        with (self.path / IPHONE_LOCK).open("a") as other:
            take(other)
            host = self.register(self.runner(platform="iphone", bundle_id="fm.bae.another-host"))
            self.exchange(host, b"E", b"E")

    def test_an_iphone_run_needs_its_hosts_bundle_id(self):
        with self.assertRaisesRegex(ValueError, "needs that ID"):
            self.launch("cases", "iphone", bundle_id=None)

    def test_a_wait_for_another_runs_turn_does_not_count_against_the_limit(self):
        clock = ManualClock()
        own = OwnTime(1.0, clock)
        lock_path = self.path / "bae-foreground.lock"
        with (
            redirect_stdout(io.StringIO()),
            lock_path.open("a") as owner_file,
            lock_path.open("a") as file,
            socket.socket() as listener,
        ):
            owner = Turn(owner_file, "case", "the owner", clock)
            owner.acquire(())
            foreground = Foreground(listener, file, own, RUN_NAME)
            clock.read.clear()
            waiting = threading.Thread(target=foreground.take_turn, args=("case",))
            waiting.start()
            # The waiting turn read its start; the owner then holds its turn
            # past the waiting run's whole limit.
            self.assertTrue(clock.read.wait(5))
            clock.now = 100.0
            owner.release(interrupted=False)
            waiting.join(5)
            self.assertFalse(waiting.is_alive())
            self.assertEqual(own.waited, 100.0)
            self.assertEqual(own.spent(), 0.0)
            self.assertEqual(foreground.time_left(), 1.0)
            foreground.release()

    def test_a_run_past_its_own_limit_ends_itself(self):
        process = self.runner(own_limit=0.5)
        self.assertIn("its limit of 0.5s", self.notice(process, "The run spent"))
        self.assertNotEqual(process.wait(timeout=10), 0)
        self.assert_available("bae-foreground.lock")

    def test_a_turn_held_past_the_hold_limit_fails_its_run(self):
        clock = ManualClock()
        with (
            redirect_stdout(io.StringIO()),
            (self.path / "bae-foreground.lock").open("a") as file,
            socket.socket() as listener,
        ):
            # A reader with nothing to read: only the limit ends the wait.
            quiet, other = socket.socketpair()
            self.addCleanup(quiet.close)
            self.addCleanup(other.close)
            foreground = Foreground(listener, file, OwnTime(None, clock), RUN_NAME, hold_limit=90.0)
            foreground.take_turn("case")
            clock.now = 90.0
            with self.assertRaisesRegex(OverLimit, "more than a turn may take"):
                foreground.ready([quiet])
            foreground.release()
        self.assert_available("bae-foreground.lock")

    def test_a_run_past_a_limit_samples_its_host_before_it_stops_it(self):
        sample = sampled_by("import sys; print('threads of', *sys.argv[1:])")
        status, output = self.launch("stuck", hold_limit=0.1, sample=sample)
        self.assertEqual(status, 3, output)
        self.assertRegex(output, r"(?s)more than a turn may take.*threads of \d+ 1\n.*The command was stopped\.")

    def test_a_sample_that_fails_leaves_the_runs_reason_and_status(self):
        sample = sampled_by("import sys; print('No permission.'); sys.exit(1)")
        status, output = self.launch("stuck", hold_limit=0.1, sample=sample)
        self.assertEqual(status, 3, output)
        self.assertIn("more than a turn may take", output)
        self.assertRegex(output, r"(?s)could not sample the hosted app.*No permission\..*The command was stopped\.")

    def test_a_registration_with_no_process_id_is_refused(self):
        status, output = self.launch("no_id")
        self.assertNotEqual(status, 0, output)
        self.assertIn("The app registered with no process id.", output)
        self.assert_available("bae-foreground.lock")

    def test_healthy_launch_releases_focus_between_cases(self):
        status, output = self.launch("cases", "iphone")
        self.assertEqual(status, 0, output)
        self.assertEqual(output.count("Foreground launch waited"), 1, output)
        self.assertEqual(output.count("Foreground case waited"), 2, output)
        self.assertNotIn("interrupted", output)
        self.assert_available("bae-foreground.lock")

    def test_a_mac_launch_takes_no_turn(self):
        # The Mac's test host launches as a background-only app, which macOS
        # never activates, so its launch needs no turn; its cases take theirs.
        status, output = self.launch("mac_cases")
        self.assertEqual(status, 0, output)
        self.assertNotIn("Foreground launch", output)
        self.assertEqual(output.count("Foreground case waited"), 2, output)
        self.assert_available("bae-foreground.lock")

    def test_the_first_mac_launch_of_a_build_takes_a_turn_until_it_registers(self):
        # macOS scans a build of the test host at its first launch on the Mac
        # and shows a window that takes the Mac's key focus, so that launch
        # holds the foreground until the host registers.
        launched = self.path / "build.launched"
        status, output = self.launch("cases", launched=launched)
        self.assertEqual(status, 0, output)
        self.assertEqual(output.count("Foreground launch waited"), 1, output)
        self.assertTrue(launched.exists())
        # A later launch of the build takes none.
        status, output = self.launch("mac_cases", launched=launched)
        self.assertEqual(status, 0, output)
        self.assertNotIn("Foreground launch", output)
        self.assert_available("bae-foreground.lock")

    def test_a_mac_launch_that_waited_while_its_build_registered_gives_its_turn_back(self):
        launched = self.path / "build.launched"
        first = self.runner(launched=launched)
        first_address = self.notice(first, "host ")
        second = self.runner(launched=launched)
        self.notice(second, "Foreground launch queued")
        first_host = self.connect_host(first_address)
        second_address = self.notice(second, "host ")
        # The second launch's host starts with the foreground free.
        self.assert_available("bae-foreground.lock")
        second_host = self.connect_host(second_address)
        for host in (first_host, second_host):
            self.exchange(host, b"E", b"E")

    def test_a_ui_run_holds_one_turn_until_its_command_ends(self):
        status, output = self.launch("ui", "ui", own_limit=60.0)
        self.assertEqual(status, 0, output)
        self.assertIn("The UI run held the foreground.", output)
        self.assertEqual(output.count("Foreground run waited"), 1, output)
        self.assertNotIn("Foreground launch", output)
        self.assertNotIn("interrupted", output)
        self.assert_available("bae-foreground.lock")

    def test_a_ui_runs_own_limit_bounds_its_turn(self):
        # The hold limit of a hosted run's turns, set below the run's own
        # limit, does not end a UI run's turn.
        status, output = self.launch("hang", "ui", own_limit=1.0, hold_limit=0.2)
        self.assertNotEqual(status, 0, output)
        self.assertIn("its limit of 1s, and ended", output)
        self.assertNotIn("more than a turn may take", output)
        self.assertRegex(output, r"Foreground run waited .* held .* interrupted")
        self.assert_available("bae-foreground.lock")

    def test_a_run_that_repeats_its_cases_gets_the_limit_for_each_repetition(self):
        self.assertEqual(repetitions(["xcodebuild", "-test-iterations", "5"]), 5)
        self.assertEqual(repetitions(["xcodebuild", "test-without-building"]), 1)
        command = [sys.executable, __file__, "child", str(self.path), "ui", "-test-iterations", "5"]
        with (self.path / "command.log").open("w+") as log, redirect_stdout(log), redirect_stderr(log):
            run(self.path, "ui", command, RUN_NAME, 300.0)
            log.seek(0)
            output = log.read()
        self.assertIn("of its limit of 1500s (300s for each of 5 repetitions)", output)

    def test_a_run_with_no_repetitions_keeps_its_limit(self):
        status, output = self.launch("ui", "ui", own_limit=60.0)
        self.assertEqual(status, 0, output)
        self.assertIn("of its limit of 60s on its own work", output)

    def test_a_ui_run_needs_an_own_limit(self):
        with self.assertRaisesRegex(ValueError, "needs an own-time limit"):
            self.launch("ui", "ui")

    def test_crash_stops_the_command_and_refuses_replay(self):
        status, output = self.launch("crash", "iphone")
        self.assertNotEqual(status, 0)
        self.assertEqual(output.count("First failure from the test host."), 1, output)
        self.assertIn("The command cleaned up its child.", output)
        self.assertIn("exited before its test bundle finished", output)
        self.assertRegex(output, r"Foreground case waited .* held .* interrupted")
        self.assert_available("bae-foreground.lock")
        self.assert_available(IPHONE_LOCK)

    def test_a_failed_setup_ends_the_run_with_the_hosts_reason(self):
        status, output = self.launch("fail_setup", "iphone")
        self.assertNotEqual(status, 0, output)
        self.assertIn("could not start the tests. No display “4”.", output)
        self.assert_available("bae-foreground.lock")
        self.assert_available(IPHONE_LOCK)

    def test_a_missing_host_cannot_report_success(self):
        status, output = self.launch("missing")
        self.assertNotEqual(status, 0)
        self.assertIn("did not register", output)
        self.assert_available("bae-foreground.lock")


if __name__ == "__main__":
    if sys.argv[1:2] == ["runner"]:
        # The parent speaks the host protocol while a real child stays
        # alive until the parent closes its input or the runner stops it.
        own_limit, hold_limit = (float(value) if value else None for value in sys.argv[3:5])
        limits = {"hold_limit": hold_limit} if hold_limit else {}
        platform = sys.argv[5]
        launched = Path(sys.argv[6]) if sys.argv[6] else None
        command = [sys.executable, __file__, "address"]
        limits["bundle_id"] = sys.argv[7]
        sys.exit(run(Path(sys.argv[2]), platform, command, RUN_NAME, own_limit, launched=launched, **limits))
    elif sys.argv[1:2] == ["address"]:
        print("host " + os.environ["TEST_RUNNER_BAE_FOREGROUND"], flush=True)
        # Print each line the parent sends, until it closes the input.
        while line := sys.stdin.readline():
            print(line, end="", flush=True)
    elif sys.argv[1:2] == ["child"] and sys.argv[3] == "ui":
        # A UI run's command finds the foreground held for it and no host
        # address to register at.
        with (Path(sys.argv[2]) / "bae-foreground.lock").open("a") as peer:
            try:
                take(peer)
                sys.exit("The UI run's command found the foreground free.")
            except BlockingIOError:
                pass
        if "TEST_RUNNER_BAE_FOREGROUND" in os.environ:
            sys.exit("The UI run's command got a host address.")
        print("The UI run held the foreground.", flush=True)
    elif sys.argv[1:2] == ["child"] and sys.argv[3] == "hang":
        signal.pause()
    elif sys.argv[1:2] == ["child"]:
        host = ControlledHost(Path(sys.argv[2]))
        if sys.argv[3] == "cases":
            host.cases(launch_turn=True)
        elif sys.argv[3] == "mac_cases":
            host.cases(launch_turn=False)
        elif sys.argv[3] == "fail_setup":
            host.fail_setup()
        elif sys.argv[3] == "stuck":
            host.stuck()
        elif sys.argv[3] == "no_id":
            host.register_with_no_id()
        elif sys.argv[3] == "crash":
            host.crash()
    else:
        unittest.main()
