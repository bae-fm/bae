#!/usr/bin/env python3
"""Exercise the performance suite's comparison and its readings of the numbers
the measurements print, with fixture numbers."""

from __future__ import annotations

import argparse
import contextlib
import importlib.util
import io
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).absolute().parents[2]
MODULE_PATH = ROOT / "scripts" / "perf.py"
SPEC = importlib.util.spec_from_file_location("perf", MODULE_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError(f"cannot load {MODULE_PATH}")
PERF = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = PERF
SPEC.loader.exec_module(PERF)

QUIET = 1.0
CORES = 8


def compare(value: float, median: float | None, spread: float = 0.0, load: float = QUIET) -> str:
    baseline = None if median is None else {"median": median, "spread": spread}
    return PERF.compare(value, baseline, load, CORES)


class CompareTests(unittest.TestCase):
    def test_inside_the_tolerance_is_within(self) -> None:
        self.assertEqual(compare(124.0, 100.0), "within")
        self.assertEqual(compare(76.0, 100.0), "within")

    def test_past_the_tolerance_is_slower_or_better(self) -> None:
        self.assertEqual(compare(126.0, 100.0), "slower")
        self.assertEqual(compare(74.0, 100.0), "better")

    def test_the_baselines_spread_widens_the_tolerance(self) -> None:
        self.assertEqual(compare(140.0, 100.0, spread=0.0), "slower")
        self.assertEqual(compare(140.0, 100.0, spread=0.2), "within")
        self.assertEqual(compare(150.0, 100.0, spread=0.2), "slower")
        self.assertEqual(compare(50.0, 100.0, spread=0.2), "better")

    def test_load_over_half_the_cores_is_not_compared(self) -> None:
        self.assertEqual(compare(500.0, 100.0, load=4.01), "not compared")
        self.assertEqual(compare(500.0, 100.0, load=4.0), "slower")
        self.assertEqual(compare(100.0, None, load=5.0), "not compared")

    def test_no_baseline(self) -> None:
        self.assertEqual(compare(100.0, None), "no baseline")

    def test_a_baseline_of_zero_allows_nothing(self) -> None:
        self.assertEqual(compare(0.0, 0.0), "within")
        self.assertEqual(compare(1.0, 0.0), "slower")


class ParseTests(unittest.TestCase):
    def test_a_window_line(self) -> None:
        line = (
            "WINDOW_COST list=import order=added reach=jump n=20000 at=middle "
            "offset=10000 rows=50 median_ms=1.250"
        )
        self.assertEqual(
            PERF.parse_numbers(line), {"import/added/jump/20000/middle": (1.25, "ms")}
        )

    def test_a_window_line_whose_order_holds_spaces(self) -> None:
        line = (
            "WINDOW_COST list=import_list order=Added { newest: true } reach=scroll "
            "n=50000 at=end offset=49950 rows=50 median_ms=0.500"
        )
        self.assertEqual(
            PERF.parse_numbers(line),
            {"import_list/Added { newest: true }/scroll/50000/end": (0.5, "ms")},
        )

    def test_a_cost_line(self) -> None:
        line = "COST metric=create_library value=84.5000 unit=ms"
        self.assertEqual(PERF.parse_numbers(line), {"create_library": (84.5, "ms")})

    def test_a_queue_bench_line_in_milliseconds(self) -> None:
        line = (
            "bae, no live queries: play into an empty lane: fastest 1.200 s, "
            "median 1.500 s (runs [1.200, 1.500, 1.900])"
        )
        self.assertEqual(
            PERF.parse_numbers(line),
            {"bae, no live queries: play into an empty lane": (1500.0, "ms")},
        )

    def test_other_lines_are_ignored(self) -> None:
        self.assertEqual(PERF.parse_numbers("created a library in 80ms\ntest ok"), {})


class NamedBaselineTests(unittest.TestCase):
    def test_a_named_baseline_has_its_own_file(self) -> None:
        self.assertEqual(
            PERF.baseline_path("M1", None), PERF.BASELINES / "M1.json"
        )
        self.assertEqual(
            PERF.baseline_path("M1", "before"), PERF.BASELINES / "M1.before.json"
        )


class SummaryTests(unittest.TestCase):
    def test_median_and_spread_over_runs(self) -> None:
        runs = [{"a": (90.0, "ms")}, {"a": (100.0, "ms")}, {"a": (120.0, "ms")}]
        summary = PERF.summarize(runs)["a"]
        self.assertEqual(summary["median"], 100.0)
        self.assertAlmostEqual(summary["spread"], 0.3)
        self.assertEqual(summary["unit"], "ms")


# Stands in for `builds bazel`: records its arguments, then answers a `--list`
# run with a test for each filter but `gone` (none for an `:empty` target) and
# any other run with a cost named after the target.
STAND_IN = """
import json
import os
import sys

arguments = sys.argv[1:]
with open(os.environ["STAND_IN_CALLS"], "a") as calls:
    calls.write(json.dumps(arguments) + "\\n")
target = arguments[arguments.index("--") - 1]
if "--list" not in arguments:
    print(f"COST metric={target} value=2 unit=ms")
elif not target.endswith(":empty"):
    filters = arguments[arguments.index("--") + 1 : arguments.index("--ignored")]
    for name in filters or ["all"]:
        if name != "gone":
            print(f"measured::{name}: test")
"""


class ScenarioTests(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        stand_in = self.folder / "bazel.py"
        stand_in.write_text(STAND_IN)
        self.calls = self.folder / "calls"
        environment = {
            "BAZEL": f"{sys.executable} {stand_in}",
            "STAND_IN_CALLS": str(self.calls),
        }
        for patch in (
            mock.patch.dict(os.environ, environment),
            mock.patch.object(PERF, "LAST_RUN", self.folder / "last-run.json"),
            mock.patch.object(PERF, "BASELINES", self.folder),
            mock.patch.object(PERF, "wait_for_quiet", lambda cores: None),
        ):
            patch.start()
            self.addCleanup(patch.stop)

    def run_scenario(self, *measurements: object) -> None:
        scenario = PERF.Scenario(
            "both", measurements, "two measurements", env=(("SIZES", "7"),)
        )
        arguments = argparse.Namespace(scenarios=["both"], repeat=1, against=None)
        with mock.patch.object(PERF, "SCENARIOS", (scenario,)):
            with contextlib.redirect_stdout(io.StringIO()):
                PERF.command_run(arguments)

    def recorded_calls(self) -> list[list[str]]:
        return [json.loads(line) for line in self.calls.read_text().splitlines()]

    def test_each_measurement_is_built_then_run_and_gives_its_numbers(self) -> None:
        self.run_scenario(
            PERF.Measurement("//a:tests", ("one", "two")),
            PERF.Measurement("//b:tests", ()),
        )
        run = ["run", "--config=perf", "--run_env=SIZES=7"]
        first = [*run, "//a:tests", "--", "one", "two", "--ignored"]
        second = [*run, "//b:tests", "--", "--ignored"]
        threads = "--test-threads=1"
        self.assertEqual(
            self.recorded_calls(),
            [
                [*first, "--list", threads],
                [*second, "--list", threads],
                [*first, "--nocapture", threads],
                [*second, "--nocapture", threads],
            ],
        )
        last = json.loads(PERF.LAST_RUN.read_text())
        numbers = last["scenarios"]["both"]["numbers"]
        self.assertEqual(sorted(numbers), ["//a:tests", "//b:tests"])

    def assert_the_run_ends_before_measuring(
        self, unlisted: object, message: str
    ) -> None:
        with self.assertRaises(SystemExit) as ended:
            self.run_scenario(PERF.Measurement("//a:tests", ("one",)), unlisted)
        self.assertEqual(ended.exception.code, message)
        self.assertFalse(any("--nocapture" in call for call in self.recorded_calls()))

    def test_a_measurement_that_lists_no_test_ends_the_run(self) -> None:
        self.assert_the_run_ends_before_measuring(
            PERF.Measurement("//a:empty"), "both: //a:empty has no ignored test"
        )

    def test_a_filter_that_lists_no_test_ends_the_run(self) -> None:
        self.assert_the_run_ends_before_measuring(
            PERF.Measurement("//a:other", ("two", "gone")),
            "both: //a:other has no ignored test named gone",
        )


class RunOnceTests(unittest.TestCase):
    def test_the_largest_load_read_while_the_command_runs(self) -> None:
        loads = iter([1.0, 3.0, 9.5, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0])
        run = PERF.run_once(
            [sys.executable, "-c", "import time; time.sleep(0.3); print('done')"],
            read_load=lambda: next(loads),
            wait=0.05,
        )
        self.assertEqual(run.status, 0)
        self.assertEqual(run.output.strip(), "done")
        self.assertEqual(run.peak_load, 9.5)
        self.assertGreater(run.peak_at, 0.0)

    def test_the_load_at_the_start_counts(self) -> None:
        run = PERF.run_once(
            [sys.executable, "-c", "pass"], read_load=lambda: 7.0, wait=0.05
        )
        self.assertEqual((run.peak_load, run.peak_at), (7.0, 0.0))


if __name__ == "__main__":
    unittest.main()
