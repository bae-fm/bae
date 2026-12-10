"""bae's structural checkers as tests, and their own tests.

A check is a test tagged `check` that runs one checker over the tree it reads:
its runfiles hold exactly the files the checker reads, and the checker reads
every file under its runfiles' top. run-check.sh runs the checker and writes
the test's report, so a check takes one action, not a second one that writes
the report. A check that needs the whole repository
for its answer reads the files of the kinds it names (`//bazel/srcs:<kind>`,
bazel/check_srcs.bzl). A check whose answer for a file depends only on the
file's package or crate is one test for each package or crate, named
`<check>/<package>`, which reads that package's files alone, so a change
reruns only the tests of the packages it touches. No test_suite gathers
them: a query's `tests()` would take a suite that depends on one changed
file's test as all of its tests. `bazel test --config=check` runs the checks. A
checker's own test is tagged `checker-test`, which no check run selects.
"""

load("@rules_python//python:defs.bzl", "py_binary", "py_test")
load("@rules_shell//shell:sh_test.bzl", "sh_test")
load("//bazel:check_packages.bzl", "PACKAGES")
load("//bazel:rust_targets.bzl", "RUST_TARGETS")

def check_py_test(name, main, reads, args = [], data = [], tags = []):
    """The checker `main` over the files of the kinds in `reads`."""
    _run(
        name,
        _checker(name, main),
        args,
        ["//bazel/srcs:" + kind for kind in reads] + data,
        tags = tags,
    )

def check_sh_test(name, script, args = [], data = [], env = {}):
    """The shell checker `script`, with `data` the files it reads."""
    sh_test(
        name = name,
        srcs = ["run-check.sh"],
        args = ["$(rootpath %s)" % script] + args,
        data = [script] + data,
        env = env,
        tags = ["check"],
    )

def checker_py_test(name, main, data = [], **kwargs):
    """The test `main` of a checker or another script of the repository."""
    py_test(
        name = name,
        srcs = [main],
        main = main,
        data = data,
        deps = [":checker_modules"],
        tags = ["checker-test"],
        **kwargs
    )

def _checker(name, main):
    """The checker `main` as a program, which a check's tests run, so that it
    compiles once."""
    py_binary(
        name = name + "_checker",
        srcs = [main],
        main = main,
        deps = [":checker_modules"],
    )
    return ":%s_checker" % name

def _run(name, checker, args, data, tags = []):
    sh_test(
        name = name,
        srcs = ["run-check.sh"],
        args = ["$(rootpath %s)" % checker] + args,
        data = [checker] + data,
        tags = ["check"] + tags,
    )

def package_check(name, main, kind, args = []):
    """The checker `main` over each package's files of `kind`, one test for
    each package that holds that kind."""
    checker = _checker(name, main)
    for package, held in PACKAGES.items():
        if kind not in held:
            continue
        test = "%s/%s" % (name, package or "root")
        _run(test, checker, args, ["//%s:check_srcs_%s" % (package, kind)])

def crate_check(name, main, args = [], others = {}):
    """The checker `main` over each workspace crate's Rust files, given the
    crate's folder (`{crate}` in `args`) and its targets' root files
    (`--target` for code that ships, `--test-target` for a test, a bench or
    an example; bazel/rust_targets.bzl), one test for each crate. `others`
    maps the name of each further test to its arguments and the kinds of
    file it reads."""
    checker = _checker(name, main)
    for crate, targets in RUST_TARGETS.items():
        test = "%s/%s" % (name, crate)
        _run(
            test,
            checker,
            [argument.format(crate = crate) for argument in args] + [
                ("--test-target=" if test_target else "--target=") + path
                for path, test_target in targets.items()
            ],
            ["//%s:check_srcs_rs" % crate],
        )
    for other, (other_args, reads) in others.items():
        _run("%s/%s" % (name, other), checker, other_args, ["//bazel/srcs:" + kind for kind in reads])
