"""Check that the Apple runner's wrapper reports a run its executor stops."""

import json
import os
import signal
import subprocess
import tempfile
import unittest
from pathlib import Path

TEMPLATE = Path(__file__).resolve().parent / "apple_test_runner.template.sh"

# A runner that takes a moment to end on SIGINT, as Xcode does while it
# writes its result bundle, and that reports whether it ignores SIGTERM. One
# process, whose handler is set before it prints, so no signal comes before
# the handler.
RUNNER = """\
exec python3 -c '
import os, signal, sys, threading
def stop(*_):
    print("ending", flush=True)
    threading.Event().wait(0.2)
    print("ended", flush=True)
    sys.exit(130)
signal.signal(signal.SIGINT, stop)
ignored = signal.getsignal(signal.SIGTERM) is signal.SIG_IGN
print(f"started {os.getpgrp()} ignoring SIGTERM {ignored}", flush=True)
signal.pause()
'
"""

# The reporter's stand-in, which records what the wrapper gives it.
REPORTER = """\
import json, os, pathlib
pathlib.Path(os.environ["REPORT"]).write_text(json.dumps({
    "status": os.environ["TEST_EXIT_CODE"],
    "stopped": os.environ["TEST_STOPPED"],
    "log": pathlib.Path(os.environ["TEST_LOG_FILE"]).read_text(),
}))
"""


class AppleTestRunner(unittest.TestCase):
    def test_a_stopped_run_waits_for_the_runner_and_then_reports(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            script = root / "wrapper.sh"
            script.write_text(TEMPLATE.read_text().replace("# APPLE_RUNNER\n", RUNNER))
            reporter = root / "apps/BaeKit/AppleTestRunner/apple_test_results.py"
            reporter.parent.mkdir(parents=True)
            reporter.write_text(REPORTER)
            (root / "tmp").mkdir()
            (root / "outputs").mkdir()
            env = dict(
                os.environ,
                TEST_TMPDIR=str(root / "tmp"),
                TEST_UNDECLARED_OUTPUTS_DIR=str(root / "outputs"),
                REPORT=str(root / "report.json"),
            )
            wrapper = subprocess.Popen(
                ["/bin/bash", str(script)],
                cwd=root,
                env=env,
                stdout=subprocess.PIPE,
                text=True,
                start_new_session=True,
            )
            # Each trap is set before the runner prints.
            started = wrapper.stdout.readline()
            self.assertRegex(started, r"^started \d+ ignoring SIGTERM True\n$")
            # The executor signals each process group of the run.
            for group in (wrapper.pid, int(started.split()[1])):
                os.killpg(group, signal.SIGTERM)
            wrapper.communicate(timeout=20)
            report = json.loads((root / "report.json").read_text())
            self.assertEqual(report["stopped"], "1")
            self.assertEqual(report["status"], "130")
            self.assertEqual(report["log"], started + "ending\nended\n")


if __name__ == "__main__":
    unittest.main()
