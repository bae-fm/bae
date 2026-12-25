"""A Rust test program that another test target runs: in shards, under a
display or with a renderer.

The program is manual: it builds as the data of the test that runs it, and no
run of `bazel test //...` runs it whole. A pattern leaves out a manual target,
and the lint aspects do not follow the `data` of the test that runs it, so
`<name>_checks` applies them to the program."""

load("@coven//tools/typed-lints:aspect.bzl", "typed_lints_aspect")
load("@rules_rust//rust:defs.bzl", "rust_test", "rustfmt_aspect")

def _launched_test_checks_impl(ctx):
    checks = ctx.attr.program[OutputGroupInfo]
    return [OutputGroupInfo(
        clippy_checks = checks.clippy_checks,
        rustfmt_checks = checks.rustfmt_checks,
    )]

# The check config asks for these two output groups, so another build runs no
# lint.
launched_test_checks = rule(
    implementation = _launched_test_checks_impl,
    attrs = {
        "program": attr.label(
            aspects = [typed_lints_aspect, rustfmt_aspect],
            mandatory = True,
        ),
    },
)

def launched_rust_test(name, tags = [], **kwargs):
    """rules_rust's rust_test for a program that another test runs, and
    `<name>_checks`, the program's lints."""
    rust_test(name = name, tags = tags + ["manual"], **kwargs)
    launched_test_checks(
        name = name + "_checks",
        testonly = True,
        program = ":" + name,
    )
