"""The shots harness, the code that builds writes into an app's tests and shots
host (`builds shots harness <platform>`).

builds keeps it in agent-instructions (scripts/shots/harness), which each Mac
checks out in its home folder. The files are inputs by content, so the Macs'
different home folders change no action's key.
"""

def _shots_harness_impl(rctx):
    home = rctx.getenv("HOME")
    harness = rctx.path(home + "/dev/agent-instructions/scripts/shots/harness")
    if not harness.exists:
        fail("no shots harness at %s" % harness)
    rctx.watch_tree(harness)
    for entry in harness.readdir():
        rctx.symlink(entry, entry.basename)
    rctx.symlink(rctx.attr.build_file, "BUILD.bazel")

shots_harness = repository_rule(
    implementation = _shots_harness_impl,
    attrs = {"build_file": attr.label(allow_single_file = True)},
)
