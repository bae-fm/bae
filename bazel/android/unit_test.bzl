"""One Android unit test class, run from its module's unit-test bundle.

The bundle (unit-test-bundle.init.gradle.kts) holds the test JVM's classpath
and arguments as Gradle's testFullDebugUnitTest builds them. The test runs
the class with JUnit in the module's folder, where Gradle runs it, with the
module's sources beside it, as tests that read their own sources expect.
"""

def _android_unit_test_impl(ctx):
    java = [f for f in ctx.files._jdk if f.path.endswith("/bin/java")][0]
    lines = [
        "#!/bin/bash",
        "set -euo pipefail",
        'cd "$TEST_SRCDIR/_main/bae-android/%s"' % ctx.attr.module,
    ]
    jvm = ['-Djava.io.tmpdir="$TEST_TMPDIR"']
    if ctx.files.native_libs:
        folders = {}
        for f in ctx.files.native_libs:
            folders['"$TEST_SRCDIR/_main/%s"' % f.short_path.rsplit("/", 1)[0]] = True
        path = ":".join(folders.keys())

        # The bindings load the host bridge through JNA by the library's name;
        # it finds FFmpeg's and libvips's dylibs by @rpath, which it names no
        # folder for.
        jvm.append("-Djna.library.path=%s" % path)
        lines.append("export DYLD_FALLBACK_LIBRARY_PATH=%s" % path)
    lines.append('exec "$TEST_SRCDIR/_main/%s" @%s/%s/java.args %s org.junit.runner.JUnitCore %s' % (
        java.short_path,
        ctx.attr.bundle_from_module,
        ctx.attr.module,
        " ".join(jvm),
        ctx.attr.test_class,
    ))
    script = ctx.actions.declare_file(ctx.label.name + ".sh")
    ctx.actions.write(script, "\n".join(lines) + "\n", is_executable = True)
    runfiles = ctx.runfiles(
        files = ctx.files.bundle + ctx.files.module_srcs + ctx.files.native_libs + ctx.files._jdk,
    )
    return [DefaultInfo(executable = script, runfiles = runfiles)]

android_unit_test = rule(
    implementation = _android_unit_test_impl,
    test = True,
    attrs = {
        "test_class": attr.string(mandatory = True),
        "module": attr.string(mandatory = True),
        "bundle": attr.label(mandatory = True, doc = "The module's unit-test bundle."),
        "bundle_from_module": attr.string(
            mandatory = True,
            doc = "The bundles' folder, from the module's folder.",
        ),
        "module_srcs": attr.label_list(allow_files = True),
        "native_libs": attr.label_list(
            allow_files = True,
            doc = "The host bridge and the dylibs it loads, for the tests over the real core.",
        ),
        "_jdk": attr.label(default = "@remotejdk17_macos_aarch64//:jdk"),
    },
)
