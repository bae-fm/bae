"""Writes the Bazel files of bae's Rust workspace from its Cargo manifests.

Usage: python3 tools/bazel-gen/gen.py [--check] [--packages | --cargo]

Every member crate's BUILD.bazel, the crate universes' manifests and the
crate_universe calls (bazel/crates.MODULE.bazel) come from cargo's own
resolution, so the Bazel build compiles what cargo compiles:

- `cargo metadata` gives each crate's targets and its declared dependencies.
- `cargo tree` gives, for each build configuration (`CONFIGS`), the features
  cargo turns on in every crate and the dependencies it activates, on each
  target triple of the configuration.

A configuration is one cargo command: `dev` and `app_lint` are
scripts/clippy-crates.sh's two runs over the workspace on the Mac, and each
bridge configuration is the `cargo rustc -p bae-bridge` command of one bridge
script. A member crate's attributes select on the configuration
(//bazel/config:bridge); a crate the configuration does not build is
incompatible with it.

Third-party crates come from two crate_universe repositories. `crates`, for
`dev` and `app_lint`, reads the workspace itself. `crates_bridge`, for the
bridge configurations, reads a manifest written here
(bazel/bridge-crates/Cargo.toml) that names every third-party crate of those
configurations with exactly the features cargo turned on, per target triple,
so the shipping bridge compiles no code that only the workspace's tests turn
on.

It also writes the list of packages and the kinds of file each holds
(bazel/check_packages.bzl), from the files in the tree. --packages writes
only that list, from the tree alone; --cargo writes every file but
that list, which a Bazel test can't compute, since its tree holds only the
test's inputs. Every Bazel command checks that list as it loads the packages
(check_srcs() in bazel/check_srcs.bzl).

With --check, writes nothing and fails when a file differs from what it would
write.
"""

import ast
import json
import os
import re
import shutil
import sys
import tempfile
import tomllib
from pathlib import Path

from cargo_resolution import (
    CARGO,
    CONFIGS,
    HOST,
    MEMBER_IDS,
    MEMBERS,
    PACKAGES,
    ROOT,
    is_proc_macro,
    lib_target,
    member_builds,
    run,
)

HEADER = "# Written by tools/bazel-gen/gen.py from the Cargo manifests; do not edit.\n"

# The end of every package's BUILD file: the package's files by kind, which
# bae's checks read through the root package (bazel/check_srcs.bzl).
CHECK_SRCS = "# The package's files, by kind, that bae's checks read (bazel/check_srcs.bzl).\ncheck_srcs()\n"


# The files a build script reads, by the build dependency that reads them: a
# build script reads only its build.rs, as a Bazel input, and these. The
# fragments step reads the crate's Rust sources and, as the schema manifest
# step does, the library's schema files and the domains' homes; bae-desktop-cfg
# reads only the environment.
BUILD_DEP_READS = {
    "bae-fragments-build": ['glob(["**/*.rs"])', '["//:schema_inputs"]'],
    "bae-schema-manifest": ['["//:schema_inputs"]'],
}

# Build script environment that a member crate's script needs beyond cargo's,
# as Starlark expressions.
LIBVIPS = "$${pwd}/external/+native_dists+libvips_"
BUILD_SCRIPT_ENV = {
    "bae-pictures": "select({"
    + '"//bazel/platforms:is_android_arm64": {"LIBVIPS_DIR": "%sandroid_aarch64"}, ' % LIBVIPS
    + '"//bazel/platforms:is_android_x86_64": {"LIBVIPS_DIR": "%sandroid_x86_64"}, ' % LIBVIPS
    + '"//conditions:default": {"LIBVIPS_DIR": "%smacos"}})' % LIBVIPS,
}
BUILD_SCRIPT_DATA = {
    "bae-pictures": '["//bazel/deps:libvips"]',
}

# The cores a workspace crate's compiles ask the NativeLink workers for
# (exec property cpu_count, /Volumes/Builds/nativelink/CLIENT.md's "Ask
# cpu_count" table), for the crates whose rustc runs on more than one;
# every other action asks for the default, one. crate_universe gives a
# third-party crate's library no exec_properties, so the table names only
# workspace crates.
CPU_COUNT = {
    "bae-import": 2,
}

# Targets of a crate's BUILD file that no manifest names.
EXTRA = {
    "bae-bridge": """
# What bazel/bridge generates the bindings with, what bazel/ios installs the
# iOS bindings with, and the strings catalog that BaeKit's core strings come
# from.
exports_files([
    "install-swift-bindings.sh",
    "loc/catalog.toml",
    "swift-cancellable.py",
    "swift-cancellable.toml",
    "uniffi.toml",
])

# The localization catalog, which bazel/android generates the Android app's
# core strings from.
exports_files(["loc/catalog.toml"])

# The macOS bridge, which the Mac app links (bazel/bridge).
alias(
    name = "bae_bridge_staticlib",
    actual = "//bazel/bridge:macos_staticlib",
)
""",
}


# --- the bridge configurations' universes -------------------------------------------
ROOT_MANIFEST = tomllib.loads((ROOT / "Cargo.toml").read_text())
PATCHED = set(ROOT_MANIFEST.get("patch", {}).get("crates-io", {}))


def toml_string(value):
    return json.dumps(value)


def dependency_line(package_id, features):
    package = PACKAGES[package_id]
    name, version = package["name"], package["version"]
    key = re.sub(r"[^A-Za-z0-9_-]", "_", f"{name}-{version}")
    fields = [f"package = {toml_string(name)}"]
    source = package.get("source") or ""
    if source.startswith("git+") and name not in PATCHED:
        url, _, rest = source[4:].partition("?")
        query = rest.split("#", 1)[0]
        fields.append(f"git = {toml_string(url)}")
        for part in query.split("&"):
            if part:
                k, v = part.split("=", 1)
                fields.append(f"{k} = {toml_string(v)}")
    else:
        fields.append(f'version = "={version}"')
    fields.append("default-features = false")
    named = sorted(f for f in features if f != "default")
    if "default" in features:
        fields[-1] = "default-features = true"
    if named:
        fields.append("features = [" + ", ".join(toml_string(f) for f in named) + "]")
    return f"{key} = {{ {', '.join(fields)} }}"


def patch_table():
    lines = []
    for name, spec in ROOT_MANIFEST.get("patch", {}).get("crates-io", {}).items():
        parts = ", ".join(f"{k} = {toml_string(v)}" for k, v in spec.items())
        lines.append(f"{name} = {{ {parts} }}")
    return lines


def universe_tables(per_config):
    """Each triple's third-party crates, with the features cargo turns on in
    each, over the bridge configurations."""
    tables = {}
    for config in [c for c in CONFIGS if c.universe == "crates_bridge"]:
        for triple, _, resolution in per_config[config.name]:
            for (package_id, host), features in resolution.units.items():
                if package_id in MEMBER_IDS:
                    continue
                table = tables.setdefault(HOST if host else triple, {})
                table.setdefault(package_id, set()).update(features)
    return tables


def universe_manifest(tables):
    """The manifest that names each third-party crate of the bridge
    configurations, with its features, under the triple it is built for."""
    out = [
        HEADER,
        "# The third-party crates of the bridge's builds (tools/bazel-gen/gen.py's",
        "# CONFIGS), each with the features cargo turns on, under the triple cargo",
        "# builds it for: a build script's and a proc macro's crates under the host's.",
        "",
        "[package]",
        'name = "bae-bridge-universe"',
        'version = "0.0.0"',
        'edition = "2021"',
        "publish = false",
        "",
        "[lib]",
        'path = "lib.rs"',
        "",
        "[workspace]",
        "",
    ]
    for triple in sorted(tables):
        out.append(f'[target.{triple}.dependencies]')
        for package_id in sorted(tables[triple], key=lambda i: (PACKAGES[i]["name"], PACKAGES[i]["version"])):
            out.append(dependency_line(package_id, tables[triple][package_id]))
        out.append("")
    out.append("[patch.crates-io]")
    out.extend(patch_table())
    out.append("")
    return "\n".join(out)


def universe_lock(manifest_text):
    """The Cargo.lock cargo writes for a universe manifest, from the
    workspace's own lock, so every version stays the workspace's."""
    with tempfile.TemporaryDirectory() as folder:
        folder = Path(folder)
        (folder / "Cargo.toml").write_text(manifest_text)
        (folder / "lib.rs").write_text("")
        shutil.copy(ROOT / "Cargo.lock", folder / "Cargo.lock")
        run([CARGO, "metadata", "--format-version", "1", "--offline", "--manifest-path", str(folder / "Cargo.toml")])
        lock = (folder / "Cargo.lock").read_text()
    # Each crate of the universe is one of the workspace's, at the same
    # version, from the same source, with the same checksum, so the bridge
    # ships what cargo would.
    def entries(text):
        return {
            (p["name"], p["version"], p.get("source"), p.get("checksum"))
            for p in tomllib.loads(text)["package"]
            if p["name"] != "bae-bridge-universe"
        }

    strays = entries(lock) - entries((ROOT / "Cargo.lock").read_text())
    if strays:
        sys.exit("the bridge's universe resolved crates the workspace's Cargo.lock lacks:\n"
                 + "\n".join(f"  {n} {v} {s}" for n, v, s, _ in sorted(strays, key=str)))
    return lock


# --- BUILD files -------------------------------------------------------------------
def starlark_list(items, indent):
    if not items:
        return "[]"
    pad = " " * (indent + 4)
    return "[\n" + "".join(f"{pad}{item},\n" for item in items) + " " * indent + "]"


def by_config(values, indent, default=None):
    """A select over the configurations, or the value itself when every
    configuration that builds the crate has the same one. values maps a
    configuration's name to a rendered value."""
    distinct = set(values.values())
    if len(distinct) == 1 and (len(values) == len(CONFIGS) or default is None):
        return next(iter(distinct)).replace("\n    ", "\n")
    pad = " " * (indent + 4)
    lines = ["select({"]
    for config in CONFIGS:
        if config.name in values:
            lines.append(f'{pad}"//bazel/config:{config.name}": {values[config.name]},')
    if default is not None:
        lines.append(f'{pad}"//conditions:default": {default},')
    lines.append(" " * indent + "})")
    return "\n".join(lines)


def compatibility(configs_building):
    if len(configs_building) == len(CONFIGS):
        return None
    pad = " " * 8
    lines = ["select({"]
    for config in CONFIGS:
        if config.name in configs_building:
            lines.append(f'{pad}"//bazel/config:{config.name}": [],')
    lines.append(f'{pad}"//conditions:default": ["@platforms//:incompatible"],')
    lines.append("    })")
    return "\n".join(lines)


def dep_label(config, package_id):
    package = PACKAGES[package_id]
    if package_id in MEMBER_IDS:
        return f'"//{package["name"]}:{package["name"]}"'
    return f'"@{config.universe}//:{package["name"]}-{package["version"]}"'


def extern_name(package_id):
    lib = lib_target(PACKAGES[package_id])
    return lib["name"].replace("-", "_")


def split_deps(config, entries):
    """deps, proc_macro_deps and aliases of a list of (package id, extern name)."""
    deps, macros, aliases = [], [], {}
    for package_id, name in entries:
        label = dep_label(config, package_id)
        (macros if is_proc_macro(package_id) else deps).append(label)
        if name != extern_name(package_id):
            aliases[label] = name
    return sorted(set(deps)), sorted(set(macros)), aliases


def render_aliases(aliases):
    if not aliases:
        return "{}"
    return "{" + ", ".join(f"{k}: {json.dumps(v)}" for k, v in sorted(aliases.items())) + "}"


def rel(package, path):
    return str(Path(path).relative_to(Path(package["manifest_path"]).parent))


def config_attrs(name, builds, kinds, self_dep=None):
    """The configuration-selected crate_features, deps, proc_macro_deps and
    aliases of a crate target whose deps are the member's deps of `kinds`."""
    features, deps, macros, aliases, links = {}, {}, {}, {}, {}
    for config in CONFIGS:
        build = builds[config.name].get(name)
        if build is None:
            continue
        # The normal dependencies whose build scripts hand this crate's build
        # script their `links` metadata (DEP_<links>_<key>).
        linked = sorted({dep_label(config, p) for p, _ in build.deps["normal"] if PACKAGES[p].get("links")})
        links[config.name] = starlark_list(linked, 8)
        entries = [e for kind in kinds for e in build.deps[kind]]
        if self_dep is not None:
            entries = [e for e in entries if e[0] != MEMBERS[name]["id"]]
        d, m, a = split_deps(config, entries)
        if self_dep is not None:
            d = sorted(set(d + [self_dep]))
        features[config.name] = starlark_list([json.dumps(f) for f in build.features], 8)
        deps[config.name] = starlark_list(d, 8)
        macros[config.name] = starlark_list(m, 8)
        aliases[config.name] = render_aliases(a)
    return {
        "crate_features": by_config(features, 4, "[]"),
        "deps": by_config(deps, 4, "[]"),
        "proc_macro_deps": by_config(macros, 4, "[]"),
        "aliases": by_config(aliases, 4, "{}"),
        "link_deps": by_config(links, 4, "[]"),
    }


def phone_flags(builds, name):
    values = {}
    for config in CONFIGS:
        if name in builds[config.name]:
            flags = [json.dumps(f) for c in config.cfgs for f in ("--cfg", c)]
            values[config.name] = starlark_list(flags, 8)
    return by_config(values, 4, "[]")


def phone_env(builds, name):
    values = {}
    for config in CONFIGS:
        if name in builds[config.name]:
            env = {f"CARGO_CFG_{c.upper()}": "" for c in config.cfgs}
            values[config.name] = json.dumps(env)
    return by_config(values, 4, "{}")


# A test reads the files of its own crate and of the member crates it uses,
# from its runfiles, where CARGO_MANIFEST_DIR names its crate's folder.
# Tests that read more name it here.
TEST_DATA = {
    # The wiring tests read every crate's sources and schema files.
    "bae-fragments-build": ["//:schema_inputs"] + [f"//{n}:files" for n in sorted(MEMBERS)],
}

# FFmpeg's and libvips' dylibs, which a test binary loads through @rpath from
# its runfiles: macOS drops DYLD_* variables when Bazel's test runner, a shell
# script, starts.
DYLIB_DISTS = ["bae_ffmpeg", "bae_libvips"]
TEST_RPATHS = (
    "["
    + ", ".join(
        f'"-Clink-arg=-Wl,-rpath,@loader_path/{{test}}.runfiles/+native_dists+{d}/lib"'
        for d in ("ffmpeg_macos", "libvips_macos")
    )
    + "]"
)


def test_data(name, dev):
    labels = {f'"//{name}:files"'} | {f'"@{d}//:all"' for d in DYLIB_DISTS}
    for kind in ("normal", "dev"):
        for package_id, _ in dev.deps[kind]:
            if package_id in MEMBER_IDS:
                labels.add(f'"//{PACKAGES[package_id]["name"]}:files"')
    labels |= {json.dumps(label) for label in TEST_DATA.get(name, [])}
    return starlark_list(sorted(labels), 4)


def rule(kind, attrs):
    lines = [f"{kind}("]
    for key, value in attrs:
        if value is None:
            continue
        lines.append(f"    {key} = {value},")
    lines.append(")\n")
    return "\n".join(lines)


# A crate's include_str! and include_bytes! of a file outside its folder.
INCLUDE = re.compile(r'include_(?:str|bytes)!\(\s*"([^"]+)"\s*\)')
COMPILE_DATA = 'glob(["**"], exclude = ["BUILD.bazel", "**/*.rs"])'


def file_label(path):
    """The label of the repo file at `path`: its package is the nearest
    folder above it with a BUILD file."""
    folder = path.parent
    while not any((folder / b).exists() for b in ("BUILD.bazel", "BUILD")):
        folder = folder.parent
    return f'"//{folder.relative_to(ROOT).as_posix() if folder != ROOT else ""}:{path.relative_to(folder).as_posix()}"'


def outside_includes(package):
    """The labels of the files outside the crate's folder that its sources
    include, split into those the library's own sources include and those only
    its tests include (a *_tests.rs or tests.rs file, or one under tests/)."""
    crate = Path(package["manifest_path"]).parent
    lib, tests = set(), set()
    for source in sorted(crate.rglob("*.rs")):
        for included in INCLUDE.findall(source.read_text()):
            path = Path(os.path.normpath(source.parent / included))
            if path.is_relative_to(crate):
                continue
            relative = source.relative_to(crate)
            test_only = source.name.endswith("tests.rs") or relative.parts[0] == "tests"
            (tests if test_only else lib).add(file_label(path))
    return sorted(lib), sorted(tests)


def compile_data(labels):
    return COMPILE_DATA + (" + " + starlark_list(labels, 4) if labels else "")


def exec_properties(name):
    if name not in CPU_COUNT:
        return None
    return json.dumps({"cpu_count": str(CPU_COUNT[name])})


def render(name, builds):
    package = MEMBERS[name]
    configs_building = {c.name for c in CONFIGS if name in builds[c.name]}
    compatible = compatibility(configs_building)
    lib = lib_target(package)
    build_script = next((t for t in package["targets"] if "custom-build" in t["kind"]), None)
    bins = [t for t in package["targets"] if t["kind"] == ["bin"]]
    tests = [t for t in package["targets"] if t["kind"] == ["test"]]
    loads = set()
    lib_includes, test_includes = outside_includes(package)
    body = [
        rule(
            "filegroup",
            [
                ("name", '"schema_files"'),
                ("srcs", 'glob(["schema.toml", "**/*.sql"], allow_empty = True)'),
            ],
        ),
        rule(
            "filegroup",
            [
                ("name", '"files"'),
                ("srcs", 'glob(["**"], exclude = ["BUILD.bazel"])'),
            ],
        ),
    ]
    common = [
        ("edition", json.dumps(package["edition"])),
        ("version", json.dumps(package["version"])),
        ("compile_data", compile_data(lib_includes)),
        ("rustc_env", json.dumps({"CARGO_PKG_NAME": name})),
        ("rustc_flags", phone_flags(builds, name)),
    ]
    lib_deps_extra = []
    if build_script:
        loads.add(("@rules_rust//cargo:defs.bzl", "cargo_build_script"))
        attrs = config_attrs(name, builds, ["build"])
        build_dep_names = set()
        for config in CONFIGS:
            build = builds[config.name].get(name)
            if build:
                build_dep_names |= {PACKAGES[p]["name"] for p, _ in build.deps["build"]}
        reads = [read for dep in sorted(build_dep_names & set(BUILD_DEP_READS)) for read in BUILD_DEP_READS[dep]]
        if name in BUILD_SCRIPT_DATA:
            reads.append(BUILD_SCRIPT_DATA[name])
        data = " + ".join(dict.fromkeys(reads)) or None
        env = phone_env(builds, name)
        if name in BUILD_SCRIPT_ENV:
            env = BUILD_SCRIPT_ENV[name] + " | " + env
        body.append(
            rule(
                "cargo_build_script",
                [
                    ("name", '"build_script"'),
                    ("srcs", json.dumps([rel(package, build_script["src_path"])])),
                    ("crate_root", json.dumps(rel(package, build_script["src_path"]))),
                    ("edition", json.dumps(package["edition"])),
                    ("pkg_name", json.dumps(name)),
                    ("version", json.dumps(package["version"])),
                    ("crate_features", attrs["crate_features"]),
                    ("deps", attrs["deps"]),
                    ("proc_macro_deps", attrs["proc_macro_deps"]),
                    ("aliases", attrs["aliases"]),
                    ("link_deps", attrs["link_deps"]),
                    ("data", data),
                    ("links", json.dumps(package["links"]) if package.get("links") else None),
                    ("build_script_env", env),
                    ("rustc_flags", phone_flags(builds, name)),
                    ("target_compatible_with", compatible),
                ],
            )
        )
        lib_deps_extra = ['":build_script"']
    lib_attrs = config_attrs(name, builds, ["normal"])
    if lib_deps_extra:
        lib_attrs["deps"] = f"{lib_attrs['deps']} + {starlark_list(lib_deps_extra, 4)}"
    crate_types = set(lib["kind"]) if lib else set()
    if lib:
        kind = "rust_proc_macro" if "proc-macro" in lib["kind"] else "rust_library"
        loads.add(("@rules_rust//rust:defs.bzl", kind))
        lib_src = rel(package, lib["src_path"])
        shared = [
            ("crate_name", json.dumps(lib["name"].replace("-", "_"))),
            ("srcs", 'glob(["src/**/*.rs"])'),
            ("crate_root", json.dumps(lib_src)),
        ] + common + [
            ("crate_features", lib_attrs["crate_features"]),
            ("deps", lib_attrs["deps"]),
            ("proc_macro_deps", lib_attrs["proc_macro_deps"]),
            ("aliases", lib_attrs["aliases"]),
            ("lint_config", '":lints"'),
            ("exec_properties", exec_properties(name)),
            ("target_compatible_with", compatible),
        ]
        body.append(rule(kind, [("name", json.dumps(name))] + shared))
        if "staticlib" in crate_types:
            loads.add(("@rules_rust//rust:defs.bzl", "rust_static_library"))
            body.append(
                rule(
                    "rust_static_library",
                    [("name", json.dumps(lib["name"] + "_static"))]
                    + shared
                    + [("tags", '["manual"]')],
                )
            )
        if "cdylib" in crate_types:
            loads.add(("@rules_rust//rust:defs.bzl", "rust_shared_library"))
            body.append(
                rule(
                    "rust_shared_library",
                    [("name", json.dumps(lib["name"] + "_shared"))]
                    + shared
                    + [("tags", '["manual"]')],
                )
            )
    self_label = f'":{name}"' if lib else None
    for target in bins:
        loads.add(("@rules_rust//rust:defs.bzl", "rust_binary"))
        attrs = config_attrs(name, builds, ["normal"], self_dep=self_label) if lib else lib_attrs
        deps = attrs["deps"]
        if lib_deps_extra:
            deps = f"{deps} + {starlark_list(lib_deps_extra, 4)}"
        body.append(
            rule(
                "rust_binary",
                [
                    ("name", json.dumps(target["name"])),
                    ("crate_name", json.dumps(target["name"].replace("-", "_"))),
                    ("srcs", 'glob(["src/**/*.rs"])'),
                    ("crate_root", json.dumps(rel(package, target["src_path"]))),
                ]
                + common
                + [
                    ("crate_features", attrs["crate_features"]),
                    ("deps", deps),
                    ("proc_macro_deps", attrs["proc_macro_deps"]),
                    ("aliases", attrs["aliases"]),
                    ("lint_config", '":lints"'),
                    ("exec_properties", exec_properties(name)),
                    ("target_compatible_with", compatible),
                ],
            )
        )
    dev = builds["dev"].get(name)
    if lib and dev is not None and "proc-macro" not in lib["kind"]:
        loads.add(("@rules_rust//rust:defs.bzl", "rust_test"))
        dev_config = CONFIGS[0]
        d, m, a = split_deps(dev_config, [e for e in dev.deps["dev"] if e[0] != package["id"]])
        body.append(
            rule(
                "rust_test",
                [
                    ("name", '"unit_tests"'),
                    ("crate", f'":{name}"'),
                    ("compile_data", starlark_list(test_includes, 4) if test_includes else None),
                    ("deps", starlark_list(d, 4)),
                    ("proc_macro_deps", starlark_list(m, 4)),
                    ("aliases", render_aliases(a)),
                    ("data", test_data(name, dev)),
                    ("rustc_flags", TEST_RPATHS.format(test="unit_tests")),
                    ("lint_config", '":lints"'),
                    ("exec_properties", exec_properties(name)),
                    ("target_compatible_with", compatibility({"dev"})),
                ],
            )
        )
    if dev is not None:
        for target in tests:
            if not set(target.get("required-features", [])) <= set(dev.features):
                continue
            loads.add(("@rules_rust//rust:defs.bzl", "rust_test"))
            dev_config = CONFIGS[0]
            entries = [e for kind in ("normal", "dev") for e in dev.deps[kind] if e[0] != package["id"]]
            d, m, a = split_deps(dev_config, entries)
            if lib:
                d = sorted(set(d + [self_label]))
            if lib_deps_extra:
                d = d + lib_deps_extra
            root = rel(package, target["src_path"])
            folder = str(Path(root).parent)
            srcs = f'glob(["{folder}/**/*.rs"])' if folder != "tests" else json.dumps([root])
            body.append(
                rule(
                    "rust_test",
                    [
                        ("name", json.dumps("test_" + target["name"])),
                        ("crate_name", json.dumps(target["name"].replace("-", "_"))),
                        ("srcs", srcs),
                        ("crate_root", json.dumps(root)),
                        ("edition", json.dumps(package["edition"])),
                        ("version", json.dumps(package["version"])),
                        ("compile_data", compile_data(lib_includes + test_includes)),
                        ("rustc_env", json.dumps({"CARGO_PKG_NAME": name})),
                        ("crate_features", starlark_list([json.dumps(f) for f in dev.features], 4)),
                        ("deps", starlark_list(d, 4)),
                        ("proc_macro_deps", starlark_list(m, 4)),
                        ("aliases", render_aliases(a)),
                        ("data", test_data(name, dev)),
                        ("rustc_flags", TEST_RPATHS.format(test="test_" + target["name"])),
                        ("lint_config", '":lints"'),
                        ("exec_properties", exec_properties(name)),
                        ("target_compatible_with", compatibility({"dev"})),
                    ],
                )
            )
    # The workspace's lints, which rustc applies to every target of the crate
    # and clippy adds its own to.
    loads.add(("@rules_rust//cargo:defs.bzl", "extract_cargo_lints"))
    body.insert(
        1,
        rule(
            "extract_cargo_lints",
            [
                ("name", '"lints"'),
                ("manifest", '"Cargo.toml"'),
                ("workspace", '"//:Cargo.toml"'),
            ],
        ),
    )
    exported = sorted(
        label.split(":", 1)[1].rstrip('"')
        for other in MEMBERS.values()
        for label in sum(outside_includes(other), [])
        if label.startswith(f'"//{name}:') and label.split(":", 1)[1] not in EXTRA.get(name, "")
    )
    if exported:
        body.append(
            "# The files other crates include.\n"
            + rule("exports_files", [("srcs", starlark_list([json.dumps(f) for f in exported], 4))])
            .replace("exports_files(\n    srcs = ", "exports_files(\n    ")
        )
    if name in EXTRA:
        body.append(EXTRA[name].lstrip("\n"))
    loads.add(("//bazel:check_srcs.bzl", "check_srcs"))
    body.append(CHECK_SRCS)
    header = HEADER + "\n"
    by_file = {}
    for path, symbol in sorted(loads):
        by_file.setdefault(path, []).append(symbol)
    for path, symbols in sorted(by_file.items()):
        header += f"load({json.dumps(path)}, " + ", ".join(json.dumps(s) for s in sorted(symbols)) + ")\n"
    header += '\npackage(default_visibility = ["//visibility:public"])\n\n'
    return header + "\n".join(body)


def crates_module(universes):
    """bazel/crates.MODULE.bazel: one crate_universe repository per
    configuration."""
    out = [HEADER, 'crate = use_extension("@rules_rust//crate_universe:extensions.bzl", "crate")', ""]
    universes = [CONFIGS[0], CONFIGS[1]]
    for config in universes:
        triples = sorted(set(t for c in CONFIGS if c.universe == config.universe for t in c.triples) | {HOST})
        if config.name == "dev":
            out.append(f"# The third-party crates of {config.what}.")
        else:
            out.append("# The third-party crates of the bridge's builds.")
        if config.name == "dev":
            # crate_universe finds the members through the workspace's manifest.
            manifests = ["//:Cargo.toml"]
            out.append("crate.from_cargo(")
            out.append(f'    name = "{config.universe}",')
            out.append('    cargo_lockfile = "//:Cargo.lock",')
            out.append('    lockfile = "//:cargo-bazel-lock.json",')
        else:
            folder = "//bazel/bridge-crates"
            manifests = [f"{folder}:Cargo.toml"]
            out.append("crate.from_cargo(")
            out.append(f'    name = "{config.universe}",')
            out.append(f'    cargo_lockfile = "{folder}:Cargo.lock",')
            out.append(f'    lockfile = "{folder}:cargo-bazel-lock.json",')
        out.append("    manifests = " + starlark_list([json.dumps(m) for m in manifests], 4) + ",")
        out.append("    supported_platform_triples = " + starlark_list([json.dumps(t) for t in triples], 4) + ",")
        out.append(")")
        out.append(f'use_repo(crate, "{config.universe}")')
        out.append("")
    return "\n".join(out)


def config_build():
    """bazel/config/BUILD.bazel: the flag that names the configuration a
    crate builds in, and a setting for each value."""
    out = [
        HEADER,
        'load("@bazel_skylib//rules:common_settings.bzl", "string_flag")',
        'load("//bazel:check_srcs.bzl", "check_srcs")',
        "",
        'package(default_visibility = ["//visibility:public"])',
        "",
        "# The cargo command whose resolution the Rust crates build with: dev is",
        "# the workspace's tests and lints, app_lint the lints of the apps'",
        "# release builds (.bazelrc's app-lint config), and each other value one",
        "# bridge build (bazel/bridge sets it).",
        "string_flag(",
        '    name = "bridge",',
        '    build_setting_default = "dev",',
        "    values = " + starlark_list([json.dumps(c.name) for c in CONFIGS], 4) + ",",
        ")",
        "",
    ]
    for config in CONFIGS:
        out += [
            f"# {config.what}",
            "config_setting(",
            f"    name = {json.dumps(config.name)},",
            f'    flag_values = {{":bridge": {json.dumps(config.name)}}},',
            ")",
            "",
        ]
    out.append(CHECK_SRCS)
    return "\n".join(out)



# --- the packages whose check inputs the root package gathers -----------------------
PACKAGES_FILE = Path("bazel/check_packages.bzl")
SRCS = Path("bazel/check_srcs.bzl")


def git_files(*arguments):
    listed = run(["git", "ls-files", "-z", *arguments])
    return sorted(name for name in listed.split("\0") if name)


def bzl_kinds(text):
    """KINDS of bazel/check_srcs.bzl: each kind's globs within a package."""
    body = re.search(r"^KINDS = (\{\n.*?^\})", text, re.M | re.S)
    if not body:
        raise SystemExit(f"{SRCS}: no KINDS")
    return ast.literal_eval(re.sub(r"#.*", "", body.group(1)))


def bazel_ignored():
    return {
        line.strip()
        for line in (ROOT / ".bazelignore").read_text().splitlines()
        if line.strip() and not line.startswith("#")
    }


def tree_files(text):
    """Every file that Bazel's globs in check_srcs() see: the tree but git's
    folder, .bazelignore's folders and IGNORED's paths, with the folders of
    TRACKED_UNDER_IGNORED kept. In a Bazel test's runfiles the tree is the
    test's inputs, without the files Bazel wrote for the test itself, which
    link into bazel-out."""
    ignored = [glob_pattern(glob) for glob in bzl_list(text, "IGNORED")]
    tracked = bzl_list(text, "TRACKED_UNDER_IGNORED")
    hidden = bazel_ignored() | {".git"}

    def kept(name):
        if any(name == folder or name.startswith(folder + "/") for folder in tracked):
            return True
        return not any(pattern.match(name) for pattern in ignored)

    def holds_kept(folder):
        return any(other.startswith(folder + "/") for other in tracked) or kept(folder + "/x")

    files = []
    for folder, folders, names in os.walk(ROOT, followlinks=True):
        prefix = Path(folder).relative_to(ROOT).as_posix()
        prefix = "" if prefix == "." else prefix + "/"
        folders[:] = [
            name for name in folders if prefix + name not in hidden and holds_kept(prefix + name)
        ]
        files += [
            prefix + name
            for name in names
            if kept(prefix + name) and "/bazel-out/" not in os.path.realpath(os.path.join(folder, name))
        ]
    return files


def packages_file(generated):
    """bazel/check_packages.bzl: each package, the generated ones among them,
    with the kinds of file it holds, which check_srcs() declares a filegroup
    for."""
    text = (ROOT / SRCS).read_text()
    kinds = {kind: [glob_pattern(glob) for glob in globs] for kind, globs in bzl_kinds(text).items()}
    files = set(tree_files(text)) | {str(path) for path in generated if path.name == "BUILD.bazel"}
    packages = {str(Path(name).parent) for name in files if Path(name).name == "BUILD.bazel"}
    packages = {"" if package == "." else package for package in packages}
    held = {package: set() for package in packages}
    for name in files:
        package = str(Path(name).parent)
        while package not in held and package != ".":
            package = str(Path(package).parent)
        package = "" if package == "." else package
        inside = name[len(package) + 1 :] if package else name
        held[package] |= {kind for kind, patterns in kinds.items() if any(p.match(inside) for p in patterns)}
    lines = "".join(
        f'    "{package}": [{", ".join(json.dumps(kind) for kind in sorted(held[package]))}],\n'
        for package in sorted(held)
    )
    return (
        HEADER
        + '"""Every package of the repository, the root\'s as "", with the kinds of\n'
        + 'file it holds (bazel/check_srcs.bzl)."""\n\n'
        + f"PACKAGES = {{\n{lines}}}\n"
    )


def bzl_list(text: str, name: str) -> list[str]:
    body = re.search(rf"^{name} = \[\n(.*?)^\]", text, re.M | re.S)
    if not body:
        raise SystemExit(f"{SRCS}: no {name} list")
    return re.findall(r'^\s*"([^"]+)",', body.group(1), re.M)


def glob_pattern(glob: str) -> re.Pattern[str]:
    """A Bazel glob as a regular expression: `**` is any number of folders,
    `*` any part of one name but a leading dot."""
    parts = []
    for index, segment in enumerate(glob.split("/")):
        last = index == len(glob.split("/")) - 1
        if segment == "**":
            parts.append("(?:.*)" if last else "(?:[^/]+/)*")
            continue
        piece = "".join("[^/]*" if char == "*" else re.escape(char) for char in segment)
        # As in a shell, Bazel's `*` at the start of a name matches no
        # leading dot: `*.yml` misses `.swiftlint.yml`.
        if segment.startswith("*"):
            piece = r"(?!\.)" + piece
        parts.append(piece if last else piece + "/")
    return re.compile("".join(parts) + "$")


def excluded_tracked_files(tracked) -> list[str]:
    text = (ROOT / SRCS).read_text()
    ignored = [glob_pattern(glob) for glob in bzl_list(text, "IGNORED")]
    tracked_folders = bzl_list(text, "TRACKED_UNDER_IGNORED")
    hidden_folders = bazel_ignored()

    def hidden(name: str) -> bool:
        return any(name == folder or name.startswith(folder + "/") for folder in hidden_folders)

    def excluded(name: str) -> bool:
        if any(name.startswith(folder + "/") for folder in tracked_folders):
            return False
        return any(pattern.match(name) for pattern in ignored)

    problems = []
    for name in tracked:
        if hidden(name) or excluded(name):
            problems.append(f"{name}: git tracks it, and IGNORED in {SRCS} or .bazelignore excludes it")
    return problems


def fragment_steps():
    """bazel/fragment_steps.bzl: the build step of each crate that runs
    bae-fragments-build's, which its `links` key names."""
    steps = sorted(
        f'"//{Path(package["manifest_path"]).parent.relative_to(ROOT).as_posix()}:build_script"'
        for name, package in MEMBERS.items()
        if package.get("links") == name.replace("-", "_") + "_sql"
    )
    return (
        HEADER
        + '"""The build step of each crate that runs bae-fragments-build\'s, whose\n'
        + 'output folder holds the fragments the crate hands on."""\n\n'
        + f"FRAGMENT_STEPS = {starlark_list(steps, 0)}\n"
    )


def rust_targets():
    """bazel/rust_targets.bzl: each member crate's targets' root files, and
    whether each is a test, a bench or an example."""
    lines = []
    for name in sorted(MEMBERS):
        package = MEMBERS[name]
        folder = Path(package["manifest_path"]).parent.relative_to(ROOT).as_posix()
        targets = sorted(
            (
                Path(target["src_path"]).relative_to(ROOT).as_posix(),
                any(kind in ("test", "bench", "example") for kind in target["kind"]),
            )
            for target in package["targets"]
        )
        entries = "".join(f'        "{path}": {test},\n' for path, test in targets)
        lines.append(f'    "{folder}": {{\n{entries}    }},\n')
    return (
        HEADER
        + '"""Each member crate\'s targets: each target\'s root file, and whether\n'
        + 'the target is a test, a bench or an example, code that never ships."""\n\n'
        + "RUST_TARGETS = {\n"
        + "".join(lines)
        + "}\n"
    )


def cargo_files():
    """Every file that comes from cargo's resolution of the workspace."""
    builds, per_config = {}, {}
    for config in CONFIGS:
        builds[config.name], per_config[config.name] = member_builds(config)
    files = {}
    for name in sorted(MEMBERS):
        files[Path(MEMBERS[name]["manifest_path"]).parent.relative_to(ROOT) / "BUILD.bazel"] = render(name, builds)
    folder = Path("bazel/bridge-crates")
    manifest = universe_manifest(universe_tables(per_config))
    files[folder / "Cargo.toml"] = manifest
    files[folder / "Cargo.lock"] = universe_lock(manifest)
    files[folder / "lib.rs"] = "// The manifest needs a target; nothing builds it.\n"
    files[folder / "BUILD.bazel"] = (
        HEADER
        + '\nload("//bazel:check_srcs.bzl", "check_srcs")\n\n'
        + 'exports_files(["Cargo.toml", "Cargo.lock", "cargo-bazel-lock.json"])\n\n'
        + CHECK_SRCS
    )
    files[Path("bazel/crates.MODULE.bazel")] = crates_module(per_config)
    files[Path("bazel/config/BUILD.bazel")] = config_build()
    files[Path("bazel/config/features.bzl")] = (
        HEADER
        + '"""The bridge\'s cargo features in each bridge configuration."""\n\n'
        + "BRIDGE_FEATURES = {\n"
        + "".join(f'    "{c.name}": "{c.selection[-1]}",\n' for c in CONFIGS if c.universe == "crates_bridge")
        + "}\n"
    )
    files[Path("bazel/fragment_steps.bzl")] = fragment_steps()
    files[Path("bazel/rust_targets.bzl")] = rust_targets()
    return files


def main():
    arguments = sys.argv[1:]
    check = "--check" in arguments
    files = {} if "--packages" in arguments else cargo_files()
    if "--cargo" not in arguments:
        files[PACKAGES_FILE] = packages_file(files)
        # The tracked files that no check would read: git knows them only in
        # a checkout.
        excluded = excluded_tracked_files(git_files("--cached")) if (ROOT / ".git").exists() else []
        if excluded:
            sys.exit("\n".join(excluded))
    stale = []
    for path, text in files.items():
        target = ROOT / path
        current = target.read_text() if target.exists() else None
        if current == text:
            continue
        stale.append(str(path))
        if not check:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text)
    if check and stale:
        sys.exit(
            "These Bazel files differ from the Cargo manifests and the tree; run "
            "python3 tools/bazel-gen/gen.py:\n  " + "\n  ".join(stale)
        )

main()
