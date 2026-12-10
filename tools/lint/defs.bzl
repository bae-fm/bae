"""A lint as a test that runs a tool over source files, one action per folder.

Each folder's files go to the tool in one action, whose report holds the
tool's output when the tool fails, and nothing when it passes. Bazel caches
each report by the folder's files, the tool and its configuration, so a change
to one file reruns the tool over its folder alone. The test prints every
report that holds a finding and fails when one does, through
scripts/run-check.sh, which also writes the test's report.
"""

def _folder(path):
    return path.rpartition("/")[0]

def _lint_test_impl(ctx):
    files = [
        file
        for file in ctx.files.srcs
        if any([file.short_path.startswith(prefix) for prefix in ctx.attr.prefixes]) and
           any([file.short_path.endswith(suffix) for suffix in ctx.attr.suffixes])
    ]
    folders = {}
    for file in files:
        folders.setdefault(_folder(file.short_path), []).append(file)
    tool_args = [ctx.expand_location(arg, ctx.attr.data) for arg in ctx.attr.tool_args]
    reports = []
    for folder, group in sorted(folders.items()):
        report = ctx.actions.declare_file("%s.reports/%s.txt" % (ctx.label.name, folder or "_top"))
        arguments = ctx.actions.args()
        arguments.add(report)
        arguments.add(ctx.executable.tool)
        arguments.add_all(tool_args)
        arguments.add_all(group)
        ctx.actions.run(
            executable = ctx.executable._report,
            arguments = [arguments],
            inputs = depset(group + ctx.files.data),
            tools = [ctx.attr.tool[DefaultInfo].files_to_run],
            outputs = [report],
            env = ctx.attr.env,
            mnemonic = ctx.attr.mnemonic,
            progress_message = "%s %s" % (ctx.attr.mnemonic, folder or "."),
        )
        reports.append(report)
    findings = ctx.actions.declare_file(ctx.label.name + ".findings.sh")
    ctx.actions.write(
        findings,
        "\n".join([
            "#!/bin/sh",
            "# Prints each folder's findings and fails when there is one.",
            "status=0",
            "for report in %s; do" % " ".join(["'%s'" % report.short_path for report in reports]),
            "    if [ -s \"$report\" ]; then cat \"$report\"; status=1; fi",
            "done",
            "exit $status",
            "",
        ]),
    )

    # The check runner, which also writes the test's report.
    script = ctx.actions.declare_file(ctx.label.name + ".sh")
    ctx.actions.write(
        script,
        "#!/bin/sh\nexec '%s' sh '%s'\n" % (ctx.file._run_check.short_path, findings.short_path),
        is_executable = True,
    )
    return [DefaultInfo(
        executable = script,
        runfiles = ctx.runfiles(files = reports + [findings, ctx.file._run_check]),
    )]

lint_test = rule(
    implementation = _lint_test_impl,
    test = True,
    doc = "Runs `tool tool_args... <files>` over each folder's files of `srcs` that start with one of `prefixes` and end with one of `suffixes`; fails on a folder whose run fails.",
    attrs = {
        "data": attr.label_list(allow_files = True, doc = "What the tool reads besides the files: its configuration, its jars."),
        "env": attr.string_dict(doc = "The tool's environment."),
        "mnemonic": attr.string(mandatory = True),
        "prefixes": attr.string_list(default = [""], doc = "The folders whose files the tool reads."),
        "srcs": attr.label_list(allow_files = True, mandatory = True),
        "suffixes": attr.string_list(mandatory = True),
        "tool": attr.label(executable = True, allow_files = True, cfg = "exec", mandatory = True),
        "tool_args": attr.string_list(doc = "The arguments before the files; $(location) expands against data."),
        "_report": attr.label(default = "//tools/lint:report", executable = True, cfg = "exec"),
        "_run_check": attr.label(default = "//scripts:run-check.sh", allow_single_file = True),
    },
)
