"""bae's Android build, run by Gradle inside one Bazel action.

The Gradle build in bae-android stays the one definition of the Android app:
its flavors, resources and dependencies. A gradle_build action copies its
declared inputs into a fresh folder laid out as the checkout, runs Gradle's
tasks there on the hermetic JDK, SDK and Gradle distribution, and copies out
the files it declares. Bazel keys the action by the content of those inputs.

Gradle's dependency cache and build cache are in a Gradle home on the build
volume (GRADLE_HOME below), at the same path on every Mac: Gradle downloads
each pinned dependency there once, and a module that an edit leaves unchanged
comes from its build cache.

Each action asks NativeLink for _CORES cores, and holds Gradle's workers and
its JVMs to that many.
"""

GRADLE_HOME = "/Volumes/Builds/bazel/gradle-home"

# The cores one Gradle build uses: Kotlin compiles, dex merging and resource
# merging each run on 3 to 4.
_CORES = 4

def _staged_path(file, package):
    """The file's path in its repository, without the package's folder."""
    path = file.short_path
    if path.startswith("../"):
        path = path.split("/", 2)[2]
    if package and path.startswith(package + "/"):
        path = path[len(package) + 1:]
    return path

def _single(files, suffix, what):
    found = [f for f in files if f.path.endswith(suffix)]
    if len(found) != 1:
        fail("expected one %s (%s), found %d" % (what, suffix, len(found)))
    return found[0]

def _gradle_build_impl(ctx):
    lines = []
    inputs = []
    for f in ctx.files.srcs:
        lines.append("%s\t%s" % (f.path, _staged_path(f, "")))
        inputs.append(f)
    for target, spec in ctx.attr.staged.items():
        # "<folder>" or "<folder> <prefix to strip>"
        parts = spec.split(" ")
        folder = parts[0]
        strip = parts[1] if len(parts) > 1 else ""
        for f in target.files.to_list():
            path = _staged_path(f, target.label.package)
            if strip:
                if not path.startswith(strip):
                    fail("%s: %s does not start with %s" % (target.label, path, strip))
                path = path[len(strip):]
            lines.append("%s\t%s/%s" % (f.path, folder, path))
            inputs.append(f)
    manifest = ctx.actions.declare_file(ctx.label.name + ".stage")
    ctx.actions.write(manifest, "\n".join(lines) + "\n")

    outputs = []
    copies = []
    for name, path in ctx.attr.outs.items():
        out = ctx.actions.declare_file(name)
        outputs.append(out)
        copies.append("%s\t%s" % (path, out.path))
    groups = {}
    for name, path in ctx.attr.out_dirs.items():
        out = ctx.actions.declare_directory(name)
        outputs.append(out)
        copies.append("%s\t%s" % (path, out.path))
        groups[name.replace("/", "_")] = depset([out])
    copy_list = ctx.actions.declare_file(ctx.label.name + ".outputs")
    ctx.actions.write(copy_list, "\n".join(copies) + "\n")

    java = _single(ctx.files._jdk, "/bin/java", "java")
    platform_jar = _single(ctx.files._sdk, "/platforms/android-35/android.jar", "android.jar")
    gradle = _single(ctx.files._gradle, "/bin/gradle", "gradle")

    args = ctx.actions.args()
    args.add(manifest)
    args.add(copy_list)
    args.add(java.dirname.rsplit("/", 1)[0])
    args.add(platform_jar.dirname.rsplit("/", 2)[0])
    args.add(gradle)
    args.add(GRADLE_HOME)
    args.add(_CORES)
    args.add_all(ctx.files.init_scripts, format_each = "--init-script=@EXECROOT@/%s")
    args.add_all(["-P%s=%s" % (k, v) for k, v in ctx.attr.properties.items()])
    args.add_all(ctx.attr.tasks)

    ctx.actions.run(
        executable = ctx.executable._script,
        arguments = [args],
        inputs = depset(
            inputs + ctx.files.init_scripts + [manifest, copy_list],
            transitive = [depset(ctx.files._jdk), depset(ctx.files._sdk), depset(ctx.files._gradle)],
        ),
        outputs = outputs,
        mnemonic = "Gradle",
        progress_message = "Gradle %s for %%{label}" % " ".join(ctx.attr.tasks),
        execution_requirements = {
            # Gradle fetches the pinned dependencies it lacks into GRADLE_HOME.
            "requires-network": "1",
        },
    )
    return [
        DefaultInfo(files = depset(outputs)),
        OutputGroupInfo(**groups),
    ]

_gradle_build = rule(
    implementation = _gradle_build_impl,
    attrs = {
        "srcs": attr.label_list(
            allow_files = True,
            doc = "Files of the checkout, staged at their paths in it.",
        ),
        "staged": attr.label_keyed_string_dict(
            allow_files = True,
            doc = "Files staged under a folder of the checkout: \"<folder>\" or \"<folder> <prefix to strip>\".",
        ),
        "tasks": attr.string_list(mandatory = True),
        "init_scripts": attr.label_list(allow_files = [".gradle.kts"]),
        "properties": attr.string_dict(
            doc = "Gradle properties; @WORK@ is the folder the build runs in.",
        ),
        "outs": attr.string_dict(doc = "Output file name: its path in the build's folder."),
        "out_dirs": attr.string_dict(doc = "Output folder name: its path in the build's folder."),
        "_script": attr.label(
            default = "//bazel/android:gradle_action.sh",
            allow_single_file = True,
            executable = True,
            cfg = "exec",
        ),
        "_jdk": attr.label(default = "@remotejdk17_macos_aarch64//:jdk", cfg = "exec"),
        "_sdk": attr.label(default = "@android_sdk//:sdk", cfg = "exec"),
        "_gradle": attr.label(default = "@gradle_dist//:all", cfg = "exec"),
    },
)

def gradle_build(**kwargs):
    """Runs Gradle tasks over staged inputs and keeps the files they write.

    Args:
      **kwargs: The attributes of _gradle_build.
    """
    _gradle_build(exec_properties = {"cpu_count": str(_CORES)}, **kwargs)
