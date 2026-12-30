"""rust_test as the crates' BUILD files call it (build_gen_config.py's
RUST_TEST_LOAD). A target that SHARDS names runs in that many shards, each an
action of the target's cores that runs its part of the tests. libtest has no sharding of its
own, so such a target runs its binary through rust_test_shard.sh. A binary that
another test target runs is the target <name>_binary (launched_rust_test.bzl).
Each test target of the GPUI app's crates states its kind (test_kind.bzl) by its
package and name. A crate's `test_measure` target, Cargo's `measure` test with
`harness = false`, is a program and no test: it runs the crate's measurements
(scripts/perf.sh), with the dependencies and data a test has."""

load("//bazel/deps:gpui_display.bzl", "gpui_display_test")
load("//bazel/deps:gpui_shots.bzl", "gpui_renderer_test")
load("//bazel:launched_rust_test.bzl", "launched_rust_test")
load("//bazel:test_kind.bzl", "kind_tag")
load("@rules_rust//rust:defs.bzl", _rust_binary = "rust_binary", _rust_test = "rust_test")
load("@rules_shell//shell:sh_test.bzl", "sh_test")

# The test targets whose whole run takes longer than their time limit on the
# cores they ask for. Each test opens its own library, so the time of a run grows
# with the number of tests.
SHARDS = {
    "core/bae-app-base:test_growth": 3,
    "core/bae-app-base:test_integration": 16,
    "core/bae-app-base:unit_tests": 8,
    "core/bae-import/base:unit_tests": 2,
    "core/bae-import:unit_tests": 6,
    "core/bae-import/list:unit_tests": 3,
}

# The GPUI app's packages of the code that takes the shots.
_GPUI_SHOTS_PACKAGES = [
    "apps/bae-gpui/component-shots",
    "apps/bae-gpui/shots",
    "apps/bae-gpui/shots-harness",
]

def _gpui_kind(package, name):
    """The kind of the test target `name` of the GPUI app's `package`."""
    if package == "apps/bae-gpui" and name == "test_launch":
        return "xcuitest"
    if package in _GPUI_SHOTS_PACKAGES:
        return "shots-harness"

    # The app's smoke tests run the real core on a library on disk.
    if package == "apps/bae-gpui/grid-test-support" and name == "test_smoke":
        return "smoke"

    # The tests of these targets run screens in the app: app-host's test_<area>
    # targets, and most of grid-test-support's own tests.
    if package == "apps/bae-gpui/grid-test-support" or (package == "apps/bae-gpui/app-host" and name.startswith("test_")):
        return "interaction"
    return "unit"

# macOS drops DYLD_* in the test runner. Find each dist from a binary
# beside its runfiles or from a copy inside the runfiles on a worker. A shard's
# runfiles have the name of its target, and Bazel's sandbox links the binary in
# them to the one beside them.
# MSVC has no rpath option.
def _test_rpaths(name, binary):
    return select({
        "@platforms//os:macos": _rpaths(name, binary, "@loader_path", "macos"),
        "@platforms//os:linux": _rpaths(name, binary, "$$ORIGIN", "linux_x86_64"),
        "//conditions:default": [],
    })

def _rpaths(name, binary, origin, platform):
    runfiles = [target + ".runfiles" for target in ([binary] if binary == name else [binary, name])]
    return [
        "-Clink-arg=-Wl,-rpath,%s/%s/+native_dists+%s_%s/lib" % (origin, root, dist, platform)
        for root in runfiles + ["../..", "../../..", "../../../.."]
        for dist in ("ffmpeg", "libvips")
    ]

def rust_test(name, windows_runtime = None, **kwargs):
    package = native.package_name()
    if package == "apps/bae-gpui" or package.startswith("apps/bae-gpui/"):
        kwargs["tags"] = kwargs.get("tags", []) + [kind_tag(_gpui_kind(package, name))]
    if package == "apps/bae-gpui" and name == "test_launch":
        binary = name + "_binary"
        compatibility = kwargs["target_compatible_with"] + [
            "@platforms//os:linux",
            "@platforms//cpu:x86_64",
        ]
        launched_rust_test(name = binary, **(kwargs | {
            "target_compatible_with": compatibility,
        }))
        tests = []
        for display in ["x11", "wayland"]:
            test = name + "_" + display
            gpui_display_test(
                name = test,
                binary = ":" + binary,
                display = display,
                env = dict(kwargs.get("env", {}), CARGO_MANIFEST_DIR = native.package_name()),
                size = kwargs.get("size"),
                tags = kwargs.get("tags"),
                target_compatible_with = compatibility,
                timeout = "short",
            )
            tests.append(":" + test)
        native.test_suite(name = name, tests = tests)
        return

    renderer = package in [
        "apps/bae-gpui/component-shots",
        "apps/bae-gpui/shots-harness",
    ] and name == "unit_tests"
    shards = SHARDS.get("%s:%s" % (native.package_name(), name))
    binary = name + "_binary" if shards or renderer else name
    # The launcher stages the test's own runtime or the media libraries.
    # The generated media tests already declare the libvips directory.
    if windows_runtime:
        kwargs["env"] = select({
            "@rules_cc//cc/private/toolchain:msvc": dict(kwargs.get("env", {}), BAE_WINDOWS_TEST_RUNTIME = ";".join(windows_runtime)),
            "//conditions:default": kwargs.get("env", {}),
        })
    kwargs["data"] = kwargs.get("data", []) + select({
        "@rules_cc//cc/private/toolchain:msvc": [
            "//bazel:windows_test.py",
            "//scripts:check-bundled-libraries.py",
        ] + ([] if windows_runtime else ["//bazel/deps:ffmpeg_dlls"]),
        "//conditions:default": [],
    })
    if package == "core/bae-app-base" and name == "test_growth":
        # The reads and the writes of every crate, which the test runs.
        kwargs["data"] = kwargs["data"] + ["//scripts:reads", "//scripts:writes"]
        kwargs["env"] = dict(
            kwargs.get("env", {}),
            BAE_READS = "$(rootpath //scripts:reads)",
            BAE_WRITES = "$(rootpath //scripts:writes)",
        )
    kwargs["rustc_flags"] = _test_rpaths(name, binary) + kwargs.get("rustc_flags", [])
    if name == "test_measure":
        # A measurement program. `bazel build` compiles it and `bazel test`
        # never starts it.
        kwargs.pop("size", None)
        kwargs["env"] = dict(kwargs.get("env", {}), CARGO_MANIFEST_DIR = package)
        _rust_binary(name = name, testonly = True, **kwargs)
        return
    if not shards and not renderer:
        _rust_test(name = name, **kwargs)
        return

    launched_rust_test(name = binary, **kwargs)
    if renderer:
        linux = ["@platforms//os:linux", "@platforms//cpu:x86_64"]
        gpui_renderer_test(name = name, binary = ":" + binary, tags = kwargs.get("tags"), target_compatible_with = linux)
        return
    sh_test(
        name = name,
        srcs = ["//bazel:rust_test_shard.sh"],
        args = ["$(rootpath :%s)" % binary],
        data = kwargs.get("data", []) + [":" + binary, "//bazel:libtest_filter.sh"],
        # What rust_test sets for a test it runs itself: the crate's folder,
        # which tests read their fixtures from.
        env = dict(kwargs.get("env", {}), CARGO_MANIFEST_DIR = native.package_name()),
        exec_properties = kwargs.get("exec_properties", {}),
        shard_count = shards,
        size = kwargs.get("size"),
        tags = kwargs.get("tags"),
        target_compatible_with = kwargs.get("target_compatible_with"),
    )
