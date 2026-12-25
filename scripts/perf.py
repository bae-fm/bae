#!/usr/bin/env python3
"""The performance suite: bae's timed measurements, compared with baselines.

    scripts/perf.sh list
    scripts/perf.sh run [--repeat N] [--against NAME] [scenario...]
    scripts/perf.sh accept [--as NAME] [scenario...]

A scenario is one or more of the repo's ignored measurements (the `SCENARIOS`
table: each measurement's Bazel test target and test filters). They run on a
person's machine on demand, while it is otherwise idle; no CI run and no
GitHub workflow starts them. `builds bazel run --config=perf` builds each
measurement's program, on NativeLink, and runs it on this machine. That build
compiles every crate at opt-level 3 with debug assertions off, as the release
does, and without the release's link-time optimization. perf.py runs Bazel as
`builds bazel`, or as the command BAZEL names.

`run` first builds each measurement's program, by listing its tests, and exits
when a measurement lists no test, or none for one of its filters. Then it runs
each scenario `--repeat` times (3 by default). A number's
value is the median over those runs, its spread is (largest - smallest) /
median. Every number is a cost, so lower is better. It is compared with the
baseline in `perf/baselines/<machine>.json`, committed per machine, so
accepting a slower number takes a commit:

  better        below the baseline by more than the tolerance
  within        inside the tolerance
  slower        above the baseline by more than the tolerance (exit status 1)
  no baseline   the scenario's number has none yet (exit status 0)
  not compared  the machine's one-minute load was over half its cores when the
                scenario started (after waiting up to ten minutes for it to
                fall) or at any minute while it ran; the numbers are shown
                and recorded with when the load went over and how high, and
                `accept` refuses them

The tolerance is 25%, widened by the baseline's own spread. The last run
is kept in `target/perf/last-run.json` (build output, not the repo) with each
scenario's raw output beside it. `accept` copies the last run's medians and
spreads into the machine's baseline file for the person to commit.

`accept --as NAME` writes `perf/baselines/<machine>.<NAME>.json` instead, a
named baseline that a later plain `accept` leaves unchanged (a plain `accept`
overwrites only the machine's own); `run --against NAME` compares with it.

The numbers are read from three kinds of line the measurements print:
`WINDOW_COST ... median_ms=` (bae-store's `window_cost::report`),
`COST metric= value= unit=` (its `report_cost`) and the playback queue bench's
`<label>: fastest S s, median S s (runs ...)`.
"""

from __future__ import annotations

import argparse
import json
import os
import platform
import re
import statistics
import subprocess
import sys
import time
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASELINES = ROOT / "perf" / "baselines"
LAST_RUN = ROOT / "target" / "perf" / "last-run.json"

TOLERANCE = 0.25
LOAD_SHARE = 0.5
DEFAULT_REPEAT = 3
QUIET_WAIT = 600
# Seconds between the load readings of a run.
LOAD_CHECK = 60

BETTER, WITHIN, SLOWER, NO_BASELINE, NOT_COMPARED = (
    "better",
    "within",
    "slower",
    "no baseline",
    "not compared",
)

WINDOW_COST = re.compile(r"^WINDOW_COST (list=.*)$")
COST = re.compile(r"^COST metric=(\S+) value=(\S+) unit=(\S+)$")
QUEUE_BENCH = re.compile(r"^(.+): fastest [\d.]+ s, median ([\d.]+) s \(runs ")


# A test's line in the output of a test program's `--list`.
LISTED_TEST = re.compile(r"^(\S+): test$", re.MULTILINE)


@dataclass(frozen=True)
class Measurement:
    # A Bazel test target, and the filters that pick its ignored tests (none:
    # each of them).
    target: str
    filters: tuple[str, ...] = ()


@dataclass(frozen=True)
class Scenario:
    name: str
    measurements: tuple[Measurement, ...]
    summary: str
    # Environment variables the measurements read.
    env: tuple[tuple[str, str], ...] = ()


IMPORT_LIST = "//core/bae-import/list:unit_tests"
BRIDGE_IMPORT = "//bae-bridge/import:test_integration"
# The test program itself: `:test_integration` is a script that runs one of
# its shards under `bazel test`.
APP_BASE = "//core/bae-app-base:test_integration_binary"


SCENARIOS: tuple[Scenario, ...] = (
    Scenario(
        "import-list-windows",
        (Measurement(IMPORT_LIST, ("import_list_window_cost",)),),
        "reading one window of the import list, by jump and by scroll",
    ),
    Scenario(
        "import-list-search",
        (Measurement(IMPORT_LIST, ("import_list_search_window_cost",)),),
        "a text-filtered import list's windows, first jumps and typing, each size in its own store",
    ),
    Scenario(
        "library-list-windows",
        (
            Measurement("//bae-bridge/albums:unit_tests", ("window_cost",)),
            Measurement("//bae-bridge/playback:unit_tests", ("upcoming_queue_window_cost",)),
            Measurement("//bae-bridge/transfers:unit_tests", ("window_cost", "storage_list_cost")),
        ),
        "reading one window of each library list, and the playback queue's",
    ),
    Scenario(
        "playback-queue-fill",
        (Measurement("//core/bae-playback:unit_tests", ("playback_queue_bench",)),),
        "a library-sized play through the queue tables, against plain SQLite",
    ),
    Scenario(
        "scan",
        (Measurement(BRIDGE_IMPORT, ("test_scan_cost::",)),),
        "a first scan of 1,000 and 5,000 folders, flat, in one tree and with the list open",
        env=(("SCAN_SIZES", "1000,5000"),),
    ),
    Scenario(
        "scan-10k",
        (Measurement(BRIDGE_IMPORT, ("test_scan_cost::flat_folders",)),),
        "a first scan of 10,000 flat folders, without and with the import list open",
        env=(("SCAN_SIZES", "10000"),),
    ),
    Scenario(
        "import-live-query-reruns",
        (Measurement(BRIDGE_IMPORT, ("test_import_live_query_reruns::",)),),
        "how often the import screen's live queries rerun during a scan",
    ),
    Scenario(
        "first-selection",
        (Measurement(BRIDGE_IMPORT, ("test_first_selection::",)),),
        "the import pane's first value and its first and second selection in a fresh store",
    ),
    Scenario(
        "library-create",
        (Measurement(APP_BASE, ("test_library_create_cost::",)),),
        "creating a library",
    ),
    Scenario(
        "library-restore",
        (Measurement(APP_BASE, ("test_restore_cost::",)),),
        "restoring a library on a new device",
    ),
    Scenario(
        "playback-cpu",
        (Measurement("//core/bae-app-base:test_test_playback_cpu"),),
        "steady-state playback CPU",
    ),
)


def parse_numbers(output: str) -> dict[str, tuple[float, str]]:
    """Each number a measurement printed: metric -> (value, unit).

    A metric printed twice keeps its last value."""
    numbers: dict[str, tuple[float, str]] = {}
    for line in output.splitlines():
        line = line.strip()
        if match := WINDOW_COST.match(line):
            # A value may hold spaces (a Debug-printed order), so a field ends
            # where the next `key=` begins.
            fields = dict(re.findall(r"(\w+)=(.*?)(?= \w+=|$)", match.group(1)))
            metric = "/".join(
                fields[key] for key in ("list", "order", "reach", "n", "at")
            )
            numbers[metric] = (float(fields["median_ms"]), "ms")
        elif match := COST.match(line):
            numbers[match.group(1)] = (float(match.group(2)), match.group(3))
        elif match := QUEUE_BENCH.match(line):
            numbers[match.group(1)] = (float(match.group(2)) * 1000.0, "ms")
    return numbers


def summarize(runs: list[dict[str, tuple[float, str]]]) -> dict[str, dict]:
    """Median and spread of each metric over the repeated runs of a scenario."""
    summary: dict[str, dict] = {}
    for metric in sorted(set().union(*runs)):
        values = [run[metric][0] for run in runs if metric in run]
        unit = next(run[metric][1] for run in runs if metric in run)
        median = statistics.median(values)
        spread = (max(values) - min(values)) / median if median else 0.0
        summary[metric] = {"median": median, "spread": spread, "unit": unit}
    return summary


def compare(
    value: float, baseline: dict | None, load: float, cores: int
) -> str:
    """How a number stands against its baseline entry (median, spread)."""
    if load > cores * LOAD_SHARE:
        return NOT_COMPARED
    if baseline is None:
        return NO_BASELINE
    tolerance = TOLERANCE + baseline["spread"]
    if value > baseline["median"] * (1 + tolerance):
        return SLOWER
    if value < baseline["median"] * (1 - tolerance):
        return BETTER
    return WITHIN


def machine_name() -> str:
    """A stable name for this kind of machine: its model and core count."""
    model = ""
    if sys.platform == "darwin":
        model = subprocess.run(
            ["sysctl", "-n", "hw.model"], capture_output=True, text=True, check=False
        ).stdout.strip()
    model = model or f"{platform.system()}-{platform.machine()}"
    return re.sub(r"[^A-Za-z0-9._]+", "-", f"{model}-{os.cpu_count()}cores")


def baseline_path(machine: str, name: str | None) -> Path:
    """The machine's moving baseline, or its baseline named `name`."""
    return BASELINES / (f"{machine}.{name}.json" if name else f"{machine}.json")


def load_json(path: Path) -> dict:
    return json.loads(path.read_text()) if path.exists() else {}


def chosen(names: list[str]) -> list[Scenario]:
    known = {scenario.name: scenario for scenario in SCENARIOS}
    unknown = [name for name in names if name not in known]
    if unknown:
        sys.exit(f"unknown scenario {', '.join(unknown)}; `scripts/perf.sh list` names them")
    return [known[name] for name in names] if names else list(SCENARIOS)


@dataclass(frozen=True)
class Run:
    status: int
    output: str
    # The largest one-minute load read: at the start and after each wait
    # during the run, and how many seconds into the run it was read.
    peak_load: float
    peak_at: float


def bazel() -> list[str]:
    return os.environ.get("BAZEL", "builds bazel").split()


def test_command(scenario: Scenario, measurement: Measurement, output: str) -> list[str]:
    """The command that builds a measurement's program and runs it on this
    machine. `output` is `--nocapture`, which runs its tests and shows what
    they print, or `--list`, which names them."""
    return [
        *bazel(), "run", "--config=perf",
        *(f"--run_env={name}={value}" for name, value in scenario.env),
        measurement.target, "--",
        *measurement.filters, "--ignored", output, "--test-threads=1",
    ]  # fmt: skip


def build(scenario: Scenario) -> None:
    """Build each measurement's program, by listing its tests, so that the
    build's load is over before the measurement. Exits when a measurement
    lists no test, or none for one of its filters."""
    for measurement in scenario.measurements:
        listing = subprocess.run(
            test_command(scenario, measurement, "--list"),
            cwd=ROOT,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            errors="replace",
            check=False,
        )
        if listing.returncode != 0:
            sys.stderr.write(listing.stdout[-4000:])
            sys.exit(f"{scenario.name}: bazel run exited {listing.returncode}")
        tests = LISTED_TEST.findall(listing.stdout)
        missing = [
            filter_
            for filter_ in measurement.filters
            if not any(filter_ in test for test in tests)
        ]
        if missing or not tests:
            named = f" named {', '.join(missing)}" if missing else ""
            sys.exit(f"{scenario.name}: {measurement.target} has no ignored test{named}")


def run_once(
    command: list[str],
    read_load: Callable[[], float] = lambda: os.getloadavg()[0],
    wait: float = LOAD_CHECK,
) -> Run:
    """Run a command, reading the load at its start and after each `wait`
    seconds until it exits, so a load that rises mid-run is seen."""
    started = time.monotonic()
    peak, peak_at = read_load(), 0.0
    process = subprocess.Popen(
        command,
        cwd=ROOT,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        errors="replace",
    )
    while True:
        try:
            output, _ = process.communicate(timeout=wait)
            break
        except subprocess.TimeoutExpired:
            load = read_load()
            if load > peak:
                peak, peak_at = load, time.monotonic() - started
    return Run(process.returncode, output, peak, peak_at)


def run_scenario(scenario: Scenario) -> Run:
    """Run a scenario's measurements in turn, as one run of the scenario,
    ending at the first that fails."""
    started = time.monotonic()
    outputs: list[str] = []
    peak, peak_at = 0.0, 0.0
    for measurement in scenario.measurements:
        offset = time.monotonic() - started
        # `bazel run`, unlike `bazel test`, runs the program on this machine,
        # whose baseline the numbers are compared with and accepted into.
        run = run_once(test_command(scenario, measurement, "--nocapture"))
        outputs.append(run.output)
        if run.peak_load > peak:
            peak, peak_at = run.peak_load, offset + run.peak_at
        if run.status != 0:
            break
    return Run(run.status, "\n".join(outputs), peak, peak_at)


def command_list(_: argparse.Namespace) -> int:
    for scenario in SCENARIOS:
        print(f"{scenario.name:26} {scenario.summary}")
        for measurement in scenario.measurements:
            command = test_command(scenario, measurement, "--nocapture")
            print(f"{'':26} {' '.join(command)}")
    return 0


def wait_for_quiet(cores: int) -> None:
    """Wait, up to ten minutes, for the one-minute load to fall to its share."""
    waited = 0
    while os.getloadavg()[0] > cores * LOAD_SHARE and waited < QUIET_WAIT:
        if waited == 0:
            print(f"  waiting for load {os.getloadavg()[0]:.2f} to fall under {cores * LOAD_SHARE:.0f}")
        time.sleep(10)
        waited += 10


def command_run(args: argparse.Namespace) -> int:
    machine = machine_name()
    path = baseline_path(machine, args.against)
    if args.against and not path.exists():
        sys.exit(f"no baseline named {args.against}: {path.relative_to(ROOT)} does not exist")
    baselines = load_json(path).get("scenarios", {})
    cores = os.cpu_count() or 1
    last = {"machine": machine, "scenarios": {}}
    slower = 0
    print(f"machine {machine}")
    scenarios = chosen(args.scenarios)
    for scenario in scenarios:
        print(f"building {scenario.name}", flush=True)
        build(scenario)
    for scenario in scenarios:
        wait_for_quiet(cores)
        load = os.getloadavg()[0]
        print(f"\n{scenario.name} (load {load:.2f} of {cores} cores)")
        runs, logs = [], []
        peak = None  # the highest load over the share: (load, seconds into the run, repeat)
        for repeat in range(1, args.repeat + 1):
            run = run_scenario(scenario)
            logs.append(run.output)
            if run.status != 0:
                sys.stderr.write(run.output[-4000:])
                sys.exit(f"{scenario.name}: bazel run exited {run.status}")
            runs.append(parse_numbers(run.output))
            load = max(load, run.peak_load)
            if run.peak_load > cores * LOAD_SHARE and (peak is None or run.peak_load > peak[0]):
                peak = (run.peak_load, run.peak_at, repeat)
        if peak:
            print(
                f"  load went over {cores * LOAD_SHARE:g}: {peak[0]:.2f} at "
                f"{peak[1] / 60:.0f} min into run {peak[2]} of {args.repeat}; not compared"
            )
        LAST_RUN.parent.mkdir(parents=True, exist_ok=True)
        (LAST_RUN.parent / f"{scenario.name}.log").write_text("\n".join(logs))
        if not any(runs):
            sys.exit(f"{scenario.name}: the run printed no numbers")
        numbers = summarize(runs)
        recorded = {}
        for metric, number in numbers.items():
            baseline = baselines.get(scenario.name, {}).get(metric)
            verdict = compare(number["median"], baseline, load, cores)
            slower += verdict == SLOWER
            against = (
                f" (baseline {baseline['median']:.4g})" if baseline else ""
            )
            print(f"  {verdict:12} {metric}: {number['median']:.4g} {number['unit']}{against}")
            recorded[metric] = number
        last["scenarios"][scenario.name] = {
            "load": load,
            "load_over_at": None if peak is None else {"load": peak[0], "seconds": peak[1], "run": peak[2]},
            "cores": cores,
            "compared": load <= cores * LOAD_SHARE,
            "numbers": recorded,
        }
        LAST_RUN.write_text(json.dumps(last, indent=2) + "\n")
    return 1 if slower else 0


def command_accept(args: argparse.Namespace) -> int:
    last = load_json(LAST_RUN)
    if not last:
        sys.exit("no last run; `scripts/perf.sh run` first")
    if last["machine"] != machine_name():
        sys.exit(f"the last run was on {last['machine']}, not this machine")
    names = [scenario.name for scenario in chosen(args.scenarios)] if args.scenarios else list(
        last["scenarios"]
    )
    path = baseline_path(last["machine"], args.name)
    baseline = load_json(path) or {"machine": last["machine"], "scenarios": {}}
    for name in names:
        ran = last["scenarios"].get(name)
        if ran is None:
            sys.exit(f"{name}: not in the last run")
        if not ran["compared"]:
            sys.exit(
                f"{name}: the last run was recorded as not compared "
                f"(load {ran['load']:.2f} of {ran['cores']} cores); run it again on a quiet machine"
            )
    for name in names:
        baseline["scenarios"][name] = last["scenarios"][name]["numbers"]
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(baseline, indent=2, sort_keys=True) + "\n")
    print(f"wrote {', '.join(names)} to {path.relative_to(ROOT)}; commit it")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("list", help="the scenarios").set_defaults(run=command_list)
    run = commands.add_parser("run", help="run scenarios and compare with the baseline")
    run.add_argument("--repeat", type=int, default=DEFAULT_REPEAT, help="runs per scenario")
    run.add_argument(
        "--against", metavar="NAME", help="compare with the baseline accepted --as NAME"
    )
    run.add_argument("scenarios", nargs="*")
    run.set_defaults(run=command_run)
    accept = commands.add_parser("accept", help="write the last run's numbers as the baseline")
    accept.add_argument(
        "--as", dest="name", metavar="NAME", help="write a baseline named NAME, not the machine's own"
    )
    accept.add_argument("scenarios", nargs="*")
    accept.set_defaults(run=command_accept)
    args = parser.parse_args()
    return args.run(args)


if __name__ == "__main__":
    sys.exit(main())
