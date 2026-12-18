"""Robolectric's Android runtimes for the unit tests, and one test target per test class.

robolectric_runtimes writes robolectric-deps.properties, which names each
runtime jar by its Maven coordinates and its path from the file's folder, as
Robolectric reads it in offline mode, and carries the jars in its runfiles.

android_class_test runs one class of a module's android_local_test: the
module's tests compile, and their resources and classpath assemble, once, and
each class is its own Bazel test, which NativeLink caches and runs on its own.
"""

def _relative(from_folder, to):
    """The path of to from from_folder, both runfiles paths."""
    up = len(from_folder.split("/"))
    return "/".join([".."] * up) + "/" + to

def _runfiles_path(file):
    """A file's path under the runfiles root."""
    if file.short_path.startswith("../"):
        return file.short_path[len("../"):]
    return "_main/" + file.short_path

def _robolectric_runtimes_impl(ctx):
    properties = ctx.actions.declare_file("robolectric-deps.properties")
    folder = _runfiles_path(properties).rsplit("/", 1)[0]
    lines = []
    for target, coordinates in ctx.attr.runtimes.items():
        jar = target.files.to_list()
        if len(jar) != 1:
            fail("%s must be one jar" % target.label)
        # Properties ends a key at its first unescaped colon.
        key = coordinates.replace(":", "\\:")
        lines.append("%s=%s" % (key, _relative(folder, _runfiles_path(jar[0]))))
    ctx.actions.write(properties, "\n".join(sorted(lines)) + "\n")
    return [DefaultInfo(
        files = depset([properties]),
        runfiles = ctx.runfiles(files = [properties] + ctx.files.runtimes),
    )]

robolectric_runtimes = rule(
    implementation = _robolectric_runtimes_impl,
    attrs = {
        "runtimes": attr.label_keyed_string_dict(
            allow_files = [".jar"],
            doc = "Each runtime jar: its Maven coordinates.",
        ),
    },
)

_PLATFORMS = "//command_line_option:platforms"
_BRIDGE = str(Label("//bazel/config:bridge"))

def _on_the_mac_impl(settings, attr):
    # Every command takes the box's config (.bazelrc), whose target platform is
    # Linux. A test that runs on the Mac, such as the shots that draw on its
    # display, builds for the Mac, with its JDK and the Mac's crates.
    if not attr.on_the_mac:
        return {_PLATFORMS: settings[_PLATFORMS], _BRIDGE: settings[_BRIDGE]}
    return {_PLATFORMS: [str(Label("@bazel_tools//tools:host_platform"))], _BRIDGE: "dev"}

_on_the_mac = transition(
    implementation = _on_the_mac_impl,
    inputs = [_PLATFORMS, _BRIDGE],
    outputs = [_PLATFORMS, _BRIDGE],
)

def _android_class_test_impl(ctx):
    runner = ctx.attr.runner[DefaultInfo]
    flags = ["-Dbazel.test_suite=" + ctx.attr.test_class]
    flags += [ctx.expand_location(flag, ctx.attr.data) for flag in ctx.attr.jvm_flags]
    lines = [
        "#!/bin/bash",
        "set -euo pipefail",
        'export JAVA_RUNFILES="$TEST_SRCDIR"',
    ]
    if ctx.files.native_libs:
        folders = {}
        for f in ctx.files.native_libs:
            folders['$TEST_SRCDIR/%s' % _runfiles_path(f).rsplit("/", 1)[0]] = True
        path = ":".join(folders.keys())

        # The bindings load the host bridge through JNA by the library's name;
        # it finds FFmpeg's and libvips's libraries by @rpath on the Mac, which
        # it names no folder for, and by the loader's path on the box.
        lines.append('export DYLD_FALLBACK_LIBRARY_PATH="%s"' % path)
        lines.append('export LD_LIBRARY_PATH="%s"' % path)
        flags.append("-Djna.library.path=%s" % path)
    # The runner's stub runs in this shell rather than its own: macOS drops
    # DYLD_* variables from the environment of a new /bin/bash, and the stub
    # then starts java with the environment it has.
    # The stub expects bash's default options.
    lines.append("set +euo pipefail")
    lines.append('set -- %s "$@"' % " ".join(['"--jvm_flag=%s"' % flag for flag in flags]))
    lines.append('source "$TEST_SRCDIR/%s"' % _runfiles_path(ctx.executable.runner))
    script = ctx.actions.declare_file(ctx.label.name + ".sh")
    ctx.actions.write(script, "\n".join(lines) + "\n", is_executable = True)
    runfiles = ctx.runfiles(files = ctx.files.data + ctx.files.native_libs).merge(runner.default_runfiles)
    return [
        DefaultInfo(executable = script, runfiles = runfiles),
        RunEnvironmentInfo(inherited_environment = ctx.attr.env_inherit),
        OutputGroupInfo(test_cases = depset(ctx.files.test_cases)),
    ]

android_class_test = rule(
    implementation = _android_class_test_impl,
    test = True,
    cfg = _on_the_mac,
    attrs = {
        "on_the_mac": attr.bool(doc = "Whether the test runs on a Mac, and so builds for the Mac."),
        "runner": attr.label(
            mandatory = True,
            executable = True,
            cfg = "target",
            doc = "The module's android_local_test, whose stub runs the class.",
        ),
        "test_class": attr.string(mandatory = True),
        "test_cases": attr.label_list(
            allow_files = [".test_cases"],
            doc = "The list of the cases it runs, its output group `test_cases` (bazel/test_cases/test_cases.bzl).",
        ),
        "env_inherit": attr.string_list(doc = "The variables of the Bazel client's environment that the test takes."),
        "jvm_flags": attr.string_list(doc = "$(rootpath) expands, from the runfiles' _main folder, where the test runs."),
        "data": attr.label_list(allow_files = True),
        "native_libs": attr.label_list(
            allow_files = True,
            doc = "The host bridge and the dylibs it loads, for the tests over the real core.",
        ),
    },
)
