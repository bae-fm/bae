"""Place a Mac test's host in the Mac's test-host folder, then run the test.

macOS scans an app the first time it starts it from a file. The scan of the
test host takes 5 to 13 seconds, and while it runs macOS shows a "Verifying"
window that takes the Mac's key focus from the window tests that run then. A
second start from the same file needs no scan. So the runs of one build of the
host on a Mac launch it from one copy: a folder of the test-host folder that
builds names in BUILDS_TEST_HOSTS, named for the host's code signature, which
seals every file of the bundle.

    apple_test_host.py <host.app> -- <command>...

The script makes the build's folder once, under the test-host folder's lock,
from a copy at a temporary name that it then renames. It holds a shared lock on
the build's folder for as long as the command and the processes that inherit
the lock run, and with the folder's lock taken, it removes the folders of other
builds that no run holds, apart from the `KEEP_IDLE` that runs used last. It
runs the command with TEST_HOST_FOLDER, the build's folder, from which the
runner launches the host (rules_apple-macos-test-host-folder.patch), and
TEST_HOST_LAUNCHED, a file that the first launch that registers with the
foreground turns writes (apple_test_focus.py): until it exists, a window test's
launch takes a foreground turn, so that macOS scans the host while no other
window test holds the foreground.
"""

import fcntl
import os
from pathlib import Path
import re
import secrets
import shutil
import subprocess
import sys


# The variable in which builds names the test-host folder on its build volume.
TEST_HOSTS_VARIABLE = "BUILDS_TEST_HOSTS"

# How many builds' folders that no run holds stay, the ones runs used last: a
# later run of the same build launches the host with no scan.
KEEP_IDLE = 3

# The start of a folder's name while it is copied in or removed.
NEW_PREFIX = ".new-"
OLD_PREFIX = ".old-"
LOCK_SUFFIX = ".lock"
LAUNCHED_SUFFIX = ".launched"


def build_name(host):
    """The name of `host`'s build: the code directory hash of its signature,
    which hashes its Info.plist and its sealed resources, which hash every
    other file of the bundle."""
    shown = subprocess.run(
        ["/usr/bin/codesign", "--display", "--verbose=4", str(host)],
        capture_output=True,
        text=True,
        check=True,
    ).stderr
    if not re.search(r"^Sealed Resources version=", shown, re.MULTILINE):
        raise RuntimeError(f"The test host {host} seals none of its files, so its signature names no build:\n{shown}")
    found = re.search(r"^CDHash=([0-9a-f]+)$", shown, re.MULTILINE)
    if not found:
        raise RuntimeError(f"codesign gave no code directory hash of the test host {host}:\n{shown}")
    return found.group(1)


def remove(path):
    """Removes the folder `path`, whose copy of the host is read-only."""
    subprocess.run(["/bin/chmod", "-R", "u+w", str(path)], check=True)
    shutil.rmtree(path)


def place(root, host):
    """The build's folder in `root` that holds a copy of `host`, made if it is
    missing, and an open file that holds a shared lock on it."""
    name = build_name(host)
    folder = root / name
    with (root / LOCK_SUFFIX).open("a") as gate:
        fcntl.flock(gate, fcntl.LOCK_EX)
        if not folder.exists():
            new = root / (NEW_PREFIX + secrets.token_hex(8))
            new.mkdir()
            # A clone of each file, on the build volume that holds both.
            subprocess.run(["/bin/cp", "-c", "-R", str(host), str(new)], check=True)
            new.rename(folder)
        held = (root / (name + LOCK_SUFFIX)).open("a")
        fcntl.flock(held, fcntl.LOCK_SH)
        # The time a run last used the build, which `prune` keeps by.
        os.utime(folder)
        prune(root, name)
    return folder, held


def prune(root, current):
    """Removes from `root` what a placement that ended early left, and the
    folders of builds other than `current` that no run holds, apart from the
    `KEEP_IDLE` that runs used last. The caller holds `root`'s lock."""
    idle = []
    for entry in root.iterdir():
        if entry.name.startswith((NEW_PREFIX, OLD_PREFIX)):
            remove(entry)
        elif entry.is_dir() and entry.name != current:
            lock = root / (entry.name + LOCK_SUFFIX)
            held = lock.open("a")
            try:
                fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                held.close()
                continue
            idle.append((entry.stat().st_mtime, entry, lock, held))
    idle.sort(key=lambda found: found[0], reverse=True)
    for _, folder, lock, held in idle[KEEP_IDLE:]:
        old = root / (OLD_PREFIX + secrets.token_hex(8))
        folder.rename(old)
        (root / (folder.name + LAUNCHED_SUFFIX)).unlink(missing_ok=True)
        lock.unlink()
        remove(old)
    for _, _, _, held in idle:
        held.close()


def main(args):
    if len(args) < 3 or args[1] != "--":
        sys.exit("usage: apple_test_host.py <host.app> -- <command>...")
    host, command = Path(args[0]), args[2:]
    hosts = os.environ.get(TEST_HOSTS_VARIABLE)
    if not hosts:
        sys.exit(
            f"{TEST_HOSTS_VARIABLE} is not set: builds' Mac workers name the test-host folder "
            "that a Mac test launches its host from (`builds help`, NATIVELINK)."
        )
    root = Path(hosts)
    root.mkdir(exist_ok=True)
    folder, held = place(root, host)
    os.set_inheritable(held.fileno(), True)
    os.environ["TEST_HOST_FOLDER"] = str(folder)
    os.environ["TEST_HOST_LAUNCHED"] = str(root / (folder.name + LAUNCHED_SUFFIX))
    os.execvp(command[0], command)


if __name__ == "__main__":
    main(sys.argv[1:])
