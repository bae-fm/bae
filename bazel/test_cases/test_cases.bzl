"""The lists of the cases that app test targets run, which CI's test report counts.

CI builds each test target's output group `test_cases` with its test, and its
report counts each case a list names that the test's test.xml does not report
as not run (`builds help`, CI ON MAIN). A list comes from the tests' sources
at build time, so it changes with them: the rules_apple test rules take one in
their `test_cases` attribute (bazel/patches/rules_apple-test-cases-output-group.patch),
and android_class_test in its own (bazel/android/robolectric.bzl).

list_test_cases.py says how it reads each language and names each case.
"""

load("//bazel:platform_independent.bzl", "platform_independent")

_SwiftTestSourcesInfo = provider(
    doc = "The Swift of a target that a test bundle links, or of the bundle.",
    fields = {
        "linked": "the providers of the Swift modules among its deps",
        "module": "the module's name, or None for a target that is no Swift module",
        "srcs": "a depset of its Swift files",
        "defines": "the compilation conditions its compile sets",
        "context": "a depset of the Swift files of the test-only modules it uses",
        "testonly": "whether only tests use it",
    },
)

def _swift_test_sources_impl(target, ctx):
    rule = ctx.rule
    deps = [dep[_SwiftTestSourcesInfo] for dep in getattr(rule.attr, "deps", []) if _SwiftTestSourcesInfo in dep]
    context = depset(transitive = [dep.context for dep in deps] + [
        dep.srcs
        for dep in deps
        if dep.module and dep.testonly
    ])
    linked = [dep for dep in deps if dep.module]
    if rule.kind != "swift_library":
        return [_SwiftTestSourcesInfo(linked = linked, module = None, srcs = depset(), defines = [], context = context, testonly = False)]
    srcs = [f for f in rule.files.srcs if f.extension == "swift"]
    defines = [flag[len("-D"):] for flag in rule.attr.copts if flag.startswith("-D")] + rule.attr.defines
    return [_SwiftTestSourcesInfo(
        linked = linked,
        module = rule.attr.module_name or target.label.name,
        srcs = depset(srcs),
        defines = defines,
        context = context,
        testonly = rule.attr.testonly,
    )]

_swift_test_sources = aspect(
    implementation = _swift_test_sources_impl,
    attr_aspects = ["deps"],
)

def _lists_impl(ctx):
    manifest = ctx.actions.declare_file(ctx.label.name + ".json")
    outputs = {out.basename[:-len(".test_cases")]: out for out in ctx.outputs.outs}
    if sorted(outputs.keys()) != sorted(ctx.attr.lists.keys()):
        fail("%s: outs must be the lists' names with .test_cases" % ctx.label)
    if ctx.attr.language == "swift":
        # A split dependency may name a module once for each architecture.
        modules = {m.module: m for m in ctx.attr.bundle[_SwiftTestSourcesInfo].linked}.values()
        own = {f.path: True for module in modules for f in module.srcs.to_list()}
        context = [f for f in depset(transitive = [m.context for m in modules]).to_list() if f.path not in own]
        inputs = depset(context, transitive = [m.srcs for m in modules])
        defines = {define: True for module in modules for define in module.defines}
        content = {
            "language": "swift",
            "platform": ctx.attr.platform,
            "defines": sorted(defines.keys()),
            "modules": {m.module: [f.path for f in m.srcs.to_list()] for m in modules},
            "context": [f.path for f in context],
            "targets": {
                outputs[name].path: {
                    "only": [s for s in selection if not s.startswith("-")],
                    "skip": [s[1:] for s in selection if s.startswith("-")],
                }
                for name, selection in ctx.attr.lists.items()
            },
        }
    else:
        inputs = depset(ctx.files.srcs)
        content = {
            "language": "kotlin",
            "files": [f.path for f in ctx.files.srcs],
            "targets": {outputs[name].path: classes for name, classes in ctx.attr.lists.items()},
        }
    ctx.actions.write(manifest, json.encode(content))
    ctx.actions.run(
        executable = ctx.executable._tool,
        arguments = [manifest.path],
        inputs = depset([manifest], transitive = [inputs]),
        outputs = ctx.outputs.outs,
        mnemonic = "TestCaseLists",
        progress_message = "Listing the test cases of %{label}",
    )
    return [DefaultInfo(files = depset(ctx.outputs.outs))]

_test_case_lists = rule(
    implementation = _lists_impl,
    # The bundle sets its own platform, and the lists read its source files.
    cfg = platform_independent,
    attrs = {
        "language": attr.string(mandatory = True, values = ["swift", "kotlin"]),
        "lists": attr.string_list_dict(
            mandatory = True,
            doc = """Each list's name, which its file takes with `.test_cases`:
            for Swift, the types it takes, as `Type` or `Module.Type`, and those
            it leaves out after a `-`, or none for every type; for Kotlin, the
            qualified names of the classes its test runs.""",
        ),
        "bundle": attr.label(
            aspects = [_swift_test_sources],
            doc = """The Swift test bundle, whose `deps` name its test modules.
            Its rule builds the modules for its own platform, which the
            test's configuration may not be.""",
        ),
        "outs": attr.output_list(mandatory = True),
        "platform": attr.string(values = ["", "macOS", "iOS"], doc = "What a Swift `#if os(...)` holds for."),
        "srcs": attr.label_list(allow_files = [".kt"], doc = "The Kotlin files that declare the classes and the classes they descend from."),
        "_tool": attr.label(
            default = Label("//bazel/test_cases:list_test_cases"),
            executable = True,
            cfg = "exec",
        ),
    },
)

def swift_test_case_lists(name, bundle, platform, lists):
    """The case lists of test targets over one Swift test bundle.

    Args:
        name: the target's name.
        bundle: the test bundle that rules_apple's test macro makes
            (`<test>.__internal__.__test_bundle`).
        platform: macOS or iOS.
        lists: each test target's name, with the types it runs (`Type` or
            `Module.Type`) and leaves out (`-Type`), or none for every type.

    Returns:
        Each test target's name, with the label of its list.
    """
    _test_case_lists(
        name = name,
        testonly = True,
        language = "swift",
        bundle = bundle,
        lists = lists,
        outs = [test + ".test_cases" for test in lists],
        platform = platform,
    )
    return {test: ":%s.test_cases" % test for test in lists}

def kotlin_test_case_lists(name, srcs, lists):
    """The case lists of a module's Kotlin test targets.

    Args:
        name: the target's name.
        srcs: the module's test sources.
        lists: each test target's name, with the qualified names of the
            classes it runs.

    Returns:
        Each test target's name, with the label of its list.
    """
    _test_case_lists(
        name = name,
        testonly = True,
        language = "kotlin",
        lists = lists,
        outs = [test + ".test_cases" for test in lists],
        srcs = srcs,
    )
    return {test: ":%s.test_cases" % test for test in lists}

def _limit_impl(ctx):
    checked = ctx.actions.declare_file(ctx.label.name + ".checked")
    ctx.actions.run_shell(
        inputs = [ctx.file.cases],
        outputs = [checked],
        arguments = [ctx.file.cases.path, str(ctx.attr.most), checked.path, str(ctx.attr.cases.label)],
        command = """
count=$(grep -c . "$1" || true)
if [ "$count" -gt "$2" ]; then
    echo "$4 lists $count cases, more than the $2 its test target may run: split the target's tests along their own structure." >&2
    exit 1
fi
echo "$count" > "$3"
""",
        mnemonic = "TestCaseLimit",
        progress_message = "Counting the cases of %{label}",
    )
    return [DefaultInfo(files = depset([checked]))]

_test_case_limit = rule(
    implementation = _limit_impl,
    attrs = {
        "cases": attr.label(mandatory = True, allow_single_file = [".test_cases"]),
        "most": attr.int(mandatory = True),
    },
)

def test_case_limit(name, cases, most):
    """A build check that fails when the case list `cases` holds more than
    `most` cases.

    Args:
        name: the target's name.
        cases: the label of a test target's case list.
        most: the most cases the list may hold.
    """
    _test_case_limit(
        name = name,
        testonly = True,
        cases = cases,
        most = most,
    )
