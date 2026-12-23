"""Take an Android or GPUI app's shots on Linux and compare each with its board.

Bazel draws the boards of these apps on Linux, from the design system's fonts
alone, and compares them there (shots/rules.bzl in bae-fm/shots). The rules'
targets are in @shots_take, whose files come from the folder that
BUILDS_SHOTS_TAKE names. This script fills that folder twice, as `builds shots
take` does: with the component boards, whose sizes the shots test reads, and
then with the shots that the test took and the boards at the scale of each.

Usage: linux.py APP TEST_TARGET
"""

import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

RUNNER_TEMP = Path(os.environ["RUNNER_TEMP"])
TAKE = RUNNER_TEMP / "shots-take"
INPUTS = '["@@//:shots_inputs"]'
BAZEL_FLAG = f"--repo_env=BUILDS_SHOTS_TAKE={TAKE}"
# The shots programs refuse a link that leads out of the folder they read. Bazel
# gives a program links to its files, except in its hermetic sandbox, which
# gives hard links and shows the program these folders of the machine alone.
SANDBOX = ["--experimental_use_hermetic_linux_sandbox"] + [
    f"--sandbox_add_mount_pair={folder}" for folder in ("/bin", "/etc", "/lib", "/lib64", "/usr")
]


def output_of(*command):
    return subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True).stdout


def scenes(app, *arguments):
    return json.loads(output_of("shots-checker", "scenes", "--app", app, *arguments))


def drawings(chosen, scale_of):
    """The scenes that one action draws, by the action's target and scale: those
    of one screen, whose names differ in their last part."""
    groups = {}
    for scene in chosen:
        if scene["board"]:
            screen = scene["name"].rpartition(".")[0]
            scale = str(scale_of(scene)).removesuffix(".0")
            target = f"draw_{screen}_x{scale}".replace(".", "_")
            groups.setdefault((target, scale), []).append(scene["name"])
    return groups


def declare(app, groups):
    """The BUILD file that draws <groups>."""
    names = {target: names for (target, _), names in groups.items()}
    text = f"""load("@shots//shots:rules.bzl", "shots_compare", "shots_design_system", "shots_draw", "shots_prepare")

shots_design_system(name = "design_system", inputs = {INPUTS})

shots_prepare(
    name = "prepare",
    design_system = ":design_system",
    inputs = {INPUTS},
    groups = {json.dumps(names)},
)
"""
    for (target, scale), scene_names in groups.items():
        text += f"""
shots_draw(
    name = "{target}",
    platform = "{app}",
    names = {json.dumps(scene_names)},
    prepared = ":prepare",
    scale = "{scale}",
)
"""
    return text


def build(text, targets, taken=None):
    """Builds <targets> of the BUILD file <text>, and gives each one's folder."""
    shutil.rmtree(TAKE, ignore_errors=True)
    TAKE.mkdir()
    (TAKE / "BUILD.bazel").write_text(text)
    if taken:
        shutil.copytree(taken, TAKE / "taken")
    labels = [f"@shots_take//:{target}" for target in targets]
    subprocess.run(["bae-bazel", "build", BAZEL_FLAG, *SANDBOX, *labels], check=True)
    root = Path(output_of("bae-bazel", "info", "execution_root").strip())
    files = output_of(
        "bae-bazel", "cquery", BAZEL_FLAG, "--output=files", f"set({' '.join(labels)})"
    ).split()
    return {Path(file).name: root / file for file in files}


def take(app, target, sizes, taken):
    """Runs the shots test, and copies what it wrote into <taken>."""
    platform = app.upper()
    environment = os.environ | {
        f"BUILDS_SHOTS_BOARD_SIZES_{platform}": sizes,
        "BUILDS_SHOTS_SELECT_GPUI": "gpui.",
        "BUILDS_SHOTS_ENVIRONMENT_GPUI": "linux-x86_64",
    }
    test = subprocess.run(
        ["bae-bazel", "test", "--nozip_undeclared_test_outputs", "--test_output=errors"]
        + ["--test_summary=detailed", target],
        env=environment,
        check=False,
    )
    logs = Path(output_of("bae-bazel", "info", "bazel-testlogs").strip())
    taken.mkdir()
    # Each shard writes a folder of its own.
    for file in (logs / target.removeprefix("//").replace(":", "/")).glob("**/test.outputs/**/*"):
        if file.is_file():
            shutil.copy(file, taken)
    return test.returncode == 0


def main():
    app, target = sys.argv[1:]
    components = drawings((s for s in scenes(app) if s["component"]), lambda scene: 1)
    folders = build(declare(app, components), [name for name, _ in components])
    boards = [f"--boards={folder}" for folder in folders.values()]
    sizes = output_of("shots-checker", "board-sizes", "--app", app, *boards).strip()

    taken = RUNNER_TEMP / "shots-taken"
    passed = take(app, target, sizes, taken)

    # The listing fails when a scene has no usable shot, which the comparison
    # reports as a finding.
    listing = subprocess.run(
        ["shots-checker", "scenes", "--app", app, "--taken", str(taken)],
        stdout=subprocess.PIPE,
        text=True,
        check=False,
    )
    groups = drawings(json.loads(listing.stdout), lambda scene: scene["scale"])
    commit = output_of("git", "rev-parse", "HEAD").strip()
    comparison = f"""
shots_compare(
    name = "compare",
    app = "{app}",
    boards = {json.dumps([f":{name}" for name, _ in groups])},
    commit = "{commit}",
    inputs = {INPUTS},
    prefix = "{app}.",
    taken = glob(["taken/**"]),
    taken_folder = "taken",
)
"""
    made = build(declare(app, groups) + comparison, ["compare"], taken)
    print(made["compare.txt"].read_text())
    shutil.copytree(made["compare"] / "report", "shots/report")
    if not passed or (made["compare"] / "exit-code").read_text() != "0":
        sys.exit(1)


main()
