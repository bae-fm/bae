"""cargo's resolution of bae's workspace for each build configuration.

Reads `cargo metadata` once and `cargo tree` for each configuration (CONFIGS)
and target triple: which crates cargo builds, with which features, and which
dependencies it activates in each. tools/bazel-gen/gen.py writes the Bazel
files from it.
"""

import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

# The checkout `bazel run` runs in, or the tree above this file: absolute(),
# not resolve(), since in a Bazel test's runfiles the files link into the
# checkout and the generator reads the runfiles.
ROOT = (
    Path(os.environ["BUILD_WORKSPACE_DIRECTORY"])
    if "BUILD_WORKSPACE_DIRECTORY" in os.environ
    else Path(__file__).absolute().parents[2]
)
HOST = "aarch64-apple-darwin"


@dataclass
class Config:
    """One cargo command whose resolution a Bazel configuration builds."""

    name: str
    triples: list
    # cargo tree's package selection and features.
    selection: list
    edges: str = "normal,build"
    cfgs: list = field(default_factory=list)
    what: str = ""

    @property
    def universe(self):
        return "crates" if self.name in ("dev", "app_lint") else "crates_bridge"


BRIDGE = ["-p", "bae-bridge", "--features"]
CONFIGS = [
    Config(
        "dev",
        [HOST],
        # Set below, from the members' features.
        [],
        edges="normal,build,dev",
        what="scripts/clippy-crates.sh --workspace's run over every target on this Mac",
    ),
    Config(
        "macos",
        [HOST],
        BRIDGE + ["oauth-providers,cloudkit,cast,dev-reset,test-keyring"],
        what="bae-bridge/build-macos.sh, debug",
    ),
    Config(
        "ios",
        ["aarch64-apple-ios", "aarch64-apple-ios-sim"],
        BRIDGE + ["oauth-providers,cloudkit,cast,test-keyring"],
        what="bae-bridge/build-ios.sh, debug",
    ),
    Config(
        "android",
        ["aarch64-linux-android", "x86_64-linux-android"],
        BRIDGE + ["oauth-providers,cast"],
        what="bae-bridge/build-android.sh, debug",
    ),
    Config(
        "phone_host",
        [HOST],
        BRIDGE + ["oauth-providers,cast"],
        cfgs=["bae_phone"],
        what="bae-bridge/build-android-host.sh, debug",
    ),
    Config(
        "app_lint",
        [HOST],
        # Set below, from the members' features.
        [],
        what="scripts/clippy-crates.sh --workspace's run over the libraries and binaries as the apps' releases build them",
    ),
]

def run(args, env=None):
    result = subprocess.run(
        args, cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True
    )
    if result.returncode != 0:
        sys.exit(f"{' '.join(args)} failed:\n{result.stderr}")
    return result.stdout


CARGO = os.environ.get("CARGO", "cargo")
RUSTC = os.environ.get("RUSTC", "rustc")

# --- cfg expressions -----------------------------------------------------------
def triple_cfg(triple, extra):
    """The cfg names and key/value pairs rustc sets for a triple."""
    names, pairs = set(extra), set()
    for line in run([RUSTC, "--print", "cfg", "--target", triple]).splitlines():
        if "=" in line:
            key, value = line.split("=", 1)
            pairs.add((key, value.strip('"')))
        else:
            names.add(line)
    return names, pairs


def eval_cfg(expr, triple, cfg):
    if expr is None:
        return True
    if not expr.startswith("cfg("):
        return expr == triple
    names, pairs = cfg
    tokens = re.findall(r'[A-Za-z_][A-Za-z0-9_]*|"[^"]*"|[(),=]', expr[4:-1])
    pos = 0

    def parse():
        nonlocal pos
        name = tokens[pos]
        pos += 1
        if name in ("all", "any", "not") and pos < len(tokens) and tokens[pos] == "(":
            pos += 1
            values = []
            while tokens[pos] != ")":
                values.append(parse())
                if tokens[pos] == ",":
                    pos += 1
            pos += 1
            if name == "all":
                return all(values)
            if name == "any":
                return any(values)
            return not values[0]
        if pos < len(tokens) and tokens[pos] == "=":
            value = tokens[pos + 1].strip('"')
            pos += 2
            return (name, value) in pairs
        return name in names

    return parse()


# --- cargo's resolution ----------------------------------------------------------
META = json.loads(
    run([CARGO, "metadata", "--format-version", "1", "--offline", "--locked", "--all-features"])
)
PACKAGES = {p["id"]: p for p in META["packages"]}
MEMBERS = {PACKAGES[i]["name"]: PACKAGES[i] for i in META["workspace_members"]}
MEMBER_IDS = {p["id"] for p in MEMBERS.values()}

# The dev configuration compiles every member's targets with the features the
# commit hook and CI lint and test them with (scripts/clippy-crates.sh): each
# member's test features and every feature of bae-bridge.
CONFIGS[0].selection = [
    "--workspace",
    "--features",
    ",".join(
        f"{name}/{feature}"
        for name, package in sorted(MEMBERS.items())
        for feature in sorted(package["features"])
        if feature in ("test-utils", "test-instrumentation") or (name == "bae-bridge" and feature != "default")
    ),
]
# The app_lint configuration compiles every member's libraries and binaries
# with the bridge features an app release turns on: all but the two that only
# Debug builds add. cargo turns on what they imply.
CONFIGS[-1].selection = [
    "--workspace",
    "--features",
    ",".join(
        f"bae-bridge/{feature}"
        for feature in sorted(MEMBERS["bae-bridge"]["features"])
        if feature not in ("default", "test-keyring", "dev-reset")
    ),
]
NODES = {n["id"]: n for n in META["resolve"]["nodes"]}
BY_NAME_VERSION = {}
for _package in META["packages"]:
    _key = (_package["name"], _package["version"])
    if _key in BY_NAME_VERSION:
        sys.exit(f"two packages are {_key}: cargo tree cannot tell them apart")
    BY_NAME_VERSION[_key] = _package["id"]


def lib_target(package):
    for target in package["targets"]:
        if {"lib", "proc-macro", "rlib", "staticlib", "cdylib"} & set(target["kind"]):
            return target
    return None


def is_proc_macro(package_id):
    lib = lib_target(PACKAGES[package_id])
    return lib is not None and "proc-macro" in lib["kind"]


TREE_LINE = re.compile(r"^(\d+)\|(\S+) v(\S+)(?: \(.*?\))*\|([^|]*)\|")


@dataclass
class Resolution:
    """What cargo builds for one configuration on one triple."""

    # (package id, built for the host) -> features.
    units: dict
    # package id -> the package ids of its activated dependencies.
    edges: dict


def resolve(config, triple):
    env = dict(os.environ)
    if config.cfgs:
        env["RUSTFLAGS"] = " ".join(f"--cfg {c}" for c in config.cfgs)
    out = run(
        [CARGO, "tree", "--offline", "--locked", "--target", triple, "-e", config.edges]
        + config.selection
        + ["--prefix", "depth", "--format", "|{p}|{f}|", "--charset", "ascii"],
        env=env,
    )
    host_cfg = triple_cfg(HOST, [])
    target_cfg = triple_cfg(triple, config.cfgs)
    units, edges = {}, {}
    # (package id, built for the host) of the line at each depth.
    stack = []
    for line in out.splitlines():
        if not line.strip():
            continue
        match = TREE_LINE.match(line)
        if not match:
            sys.exit(f"cannot read cargo tree line: {line}")
        depth, name, version, features = match.groups()
        depth = int(depth)
        package_id = BY_NAME_VERSION[(name, version)]
        del stack[depth:]
        if depth == 0:
            host = is_proc_macro(package_id)
        else:
            parent, parent_host = stack[depth - 1]
            edges.setdefault(parent, set()).add(package_id)
            kinds = edge_kinds(parent, package_id, triple, host_cfg if parent_host else target_cfg, host_cfg)
            host = parent_host or is_proc_macro(package_id) or kinds == {"build"}
        stack.append((package_id, host))
        unit = units.setdefault((package_id, host), set())
        unit.update(f for f in features.split(",") if f)
    return Resolution(units, edges)


def edge_kinds(parent, child, triple, parent_cfg, host_cfg):
    """The kinds (normal, build, dev) of the active dependency of parent on child."""
    kinds = set()
    for dep in NODES[parent]["deps"]:
        if dep["pkg"] != child:
            continue
        for kind in dep["dep_kinds"]:
            name = kind["kind"] or "normal"
            cfg = host_cfg if name == "build" else parent_cfg
            if eval_cfg(kind["target"], triple, cfg):
                kinds.add(name)
    return kinds


def active_optional(package, features):
    """The keys of the optional dependencies that the features turn on."""
    on = set()
    for feature in features:
        items = package["features"].get(feature)
        if items is None:
            on.add(feature)
            continue
        for item in items:
            if item.startswith("dep:"):
                on.add(item[4:])
            elif "/" in item and not item.split("/", 1)[0].endswith("?"):
                on.add(item.split("/", 1)[0])
    return on


def declaration(package, dep_id, kind, target):
    """The manifest entry of package's dependency on dep_id of a kind and
    target."""
    name = PACKAGES[dep_id]["name"]
    for declared in package["dependencies"]:
        if declared["name"] == name and declared["kind"] == kind and declared.get("target") == target:
            return declared
    sys.exit(f"{package['name']} declares no {kind or 'normal'} dependency on {name} for {target}")


# --- one configuration's view of the members ---------------------------------------
@dataclass
class MemberBuild:
    features: list
    # kind -> list of (package id, extern name)
    deps: dict


def member_builds(config):
    """Each member crate the configuration builds, by name."""
    per_triple = []
    for triple in config.triples:
        resolution = resolve(config, triple)
        builds = {}
        host_cfg = triple_cfg(HOST, [])
        target_cfg = triple_cfg(triple, config.cfgs)
        for name, package in MEMBERS.items():
            units = [u for u in resolution.units if u[0] == package["id"]]
            if not units:
                continue
            features = set()
            for unit in units:
                features |= resolution.units[unit]
            for_host = all(u[1] for u in units)
            active = resolution.edges.get(package["id"], set())
            deps = {"normal": [], "build": [], "dev": []}
            optional_on = active_optional(package, features)
            for dep in NODES[package["id"]]["deps"]:
                if dep["pkg"] not in active:
                    continue
                for kind in dep["dep_kinds"]:
                    kind_name = kind["kind"] or "normal"
                    cfg = host_cfg if (kind_name == "build" or for_host) else target_cfg
                    declared = declaration(package, dep["pkg"], kind["kind"], kind["target"])
                    if declared["optional"] and (declared.get("rename") or declared["name"]) not in optional_on:
                        continue
                    if eval_cfg(kind["target"], triple, cfg):
                        entry = (dep["pkg"], dep["name"])
                        if entry not in deps[kind_name]:
                            deps[kind_name].append(entry)
            builds[name] = MemberBuild(sorted(features), deps)
        per_triple.append((triple, builds, resolution))
    first_triple, first, _ = per_triple[0]
    for triple, builds, _ in per_triple[1:]:
        if builds != first:
            sys.exit(
                f"configuration {config.name}: cargo builds the members differently on "
                f"{first_triple} and {triple}; give each triple its own configuration"
            )
    return first, per_triple
