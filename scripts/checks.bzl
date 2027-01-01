"""bae's structural checkers as tests, and their own tests.

A check is a test tagged `check` that runs one checker over the tree it reads:
its runfiles hold exactly the files the checker reads, and the checker reads
every file under its runfiles' top. run-check.sh runs the checker and writes
the test's report, so a check takes one action, not a second one that writes
the report. A check is one test for each package or crate it reads, named
`<check>/<package>`, which reads that package's files alone, so a change
reruns only the tests of the packages it touches. The name writes a package's
`/` as `+`, since one test's output folder cannot be inside another's. A check whose answer needs
more than one package reads what it needs of the others from a genrule that
extracts it, so a change reruns the other packages' tests only when the
extract changes. No test_suite gathers them: a query's `tests()` would take a
suite that depends on one changed file's test as all of its tests. `bazel test
--config=check` runs the checks. A checker's own test is tagged
`checker-test`, which no check run selects.
"""

load("@rules_python//python:defs.bzl", "py_binary", "py_test")
load("@rules_shell//shell:sh_test.bzl", "sh_test")
load("//bazel:check_packages.bzl", "PACKAGES")
load("//bazel:mac.bzl", "mac_sh_test")
load("//bazel:rust_targets.bzl", "RUST_TARGETS")

# The folders of the apps and of the Swift code they share.
_APP_FOLDERS = [
    "apps/BaeKit",
    "apps/bae-android",
    "apps/bae-ios",
    "apps/bae-macos",
]

def _packages_under(folders):
    return [
        package
        for package in PACKAGES
        if any([package == folder or package.startswith(folder + "/") for folder in folders])
    ]

def app_packages():
    """The packages of the apps' folders."""
    return _packages_under(_APP_FOLDERS)

def gpui_packages():
    """The packages of the GPUI app's folder."""
    return _packages_under(["apps/bae-gpui"])

def files_under(folder, kind):
    """The filegroups of `kind` of the package `folder` and every package
    inside it, for a check that reads a folder whose subfolders are their own
    packages, such as the Android app's source folders. Fails when no such
    package has a file of `kind`, so that a check does not read nothing after
    the folder's code moves."""
    files = [
        "//%s:check_srcs_%s" % (package, kind)
        for package, held in PACKAGES.items()
        if (package == folder or package.startswith(folder + "/")) and kind in held
    ]
    if not files:
        fail("no package under %s holds a %s file: name the folder that has the code" % (folder, kind))
    return files

# The Swift of the BaeKit modules that the Mac and iPhone apps link.
_BAEKIT_SWIFT_FOLDERS = [
    "apps/BaeKit/Sources/BaeKit",
    "apps/BaeKit/Sources/BaeKitConcurrency",
    "apps/BaeKit/Sources/BaeKitStore",
    "apps/BaeKit/Sources/BaeKitServices",
    "apps/BaeKit/Sources/BaeKitViews",
]

def _swift_files(folders):
    return [file for folder in folders for file in files_under(folder, "swift")]

# The Swift of the Mac app's own modules and of the BaeKit modules it links,
# which the checks of the Mac app's Swift read.
APP_SWIFT_FOLDERS = ["apps/bae-macos/bae/Modules"] + _BAEKIT_SWIFT_FOLDERS

APP_SWIFT = _swift_files(APP_SWIFT_FOLDERS)

# The same for the iPhone app.
IOS_APP_SWIFT_FOLDERS = ["apps/bae-ios/bae/Modules"] + _BAEKIT_SWIFT_FOLDERS

IOS_APP_SWIFT = _swift_files(IOS_APP_SWIFT_FOLDERS)

# The crates that the Windows and Linux app ships, without those of its tests,
# fixtures and shots.
_GPUI_APP_CRATES = ["apps/bae-gpui"] + ["apps/bae-gpui/" + crate for crate in [
    "album-grid",
    "album-page",
    "album-tracks",
    "bae-kit",
    "bae-kit-services",
    "bae-kit-store",
    "bae-kit-views",
    "components",
    "document-viewer",
    "form-fields",
    "import-confirmation",
    "import-preview",
    "import-window",
    "library-browse",
    "library-kit",
    "library-screen",
    "now-playing",
    "page-heading",
    "picture-gallery",
    "playback-panes",
    "playlists",
    "release-editing",
    "search-signals",
    "services",
    "settings-window",
    "sort-pills",
    "storage-cells",
    "storage-manager",
    "welcome-screen",
]]

GPUI_APP_RUST_FOLDERS = [crate + "/src" for crate in _GPUI_APP_CRATES]

GPUI_APP_RUST = ["//%s:check_srcs_rs" % crate for crate in _GPUI_APP_CRATES]

def check_sh_test(name, script, args = [], data = [], env = {}, mac = False):
    """The shell checker `script`, with `data` the files it reads. `mac` is for
    one whose tool is a Mac binary (a downloaded actionlint or node)."""
    (mac_sh_test if mac else sh_test)(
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

def checker_program(name, main):
    """The checker `main` as a program, `<name>_checker`, which a check's tests
    run, so that it compiles once."""
    py_binary(
        name = name + "_checker",
        srcs = [main],
        main = main,
        deps = [":checker_modules"],
    )
    return ":%s_checker" % name

def _run(name, checker, args, data, env = {}, mac = False):
    (mac_sh_test if mac else sh_test)(
        name = name,
        srcs = ["run-check.sh"],
        args = ["$(rootpath %s)" % checker] + args,
        data = [checker] + data,
        env = env,
        tags = ["check"],
    )

def package_tests(
        name,
        checker,
        kinds,
        args = [],
        data = [],
        extra_kinds = [],
        packages = None,
        names_files = False,
        env = {},
        mac = False):
    """The program `checker` over each package's files of `kinds`, one test for
    each of `packages` (every package, by default) that holds one of them. A
    test reads the package's files of `kinds` and `extra_kinds`, and `data`.
    With `names_files`, for a checker with a list of files it expects, each test
    names its package (`--package`) and the packages inside it (`--nested`),
    whose files it does not read. `mac` is for a checker that only a Mac
    runs."""
    for package in PACKAGES if packages == None else packages:
        held = PACKAGES[package]
        if not [kind for kind in kinds if kind in held]:
            continue
        owned = []
        if names_files:
            owned = ["--package=" + package] + [
                "--nested=" + other
                for other in PACKAGES
                if other.startswith(package + "/")
            ]
        _run(
            "%s/%s" % (name, package.replace("/", "+") or "root"),
            checker,
            args + owned,
            [
                "//%s:check_srcs_%s" % (package, kind)
                for kind in kinds + extra_kinds
                if kind in held
            ] + data,
            env = env,
            mac = mac,
        )

def package_check(name, main, kinds, **kwargs):
    """package_tests() of the Python checker `main`."""
    package_tests(name, checker_program(name, main), kinds, **kwargs)

def crate_check(name, main, args = []):
    """The checker `main` over each workspace crate's Rust files, given the
    crate's folder (`{crate}` in `args`) and its targets' root files
    (`--target` for code that ships, `--test-target` for a test, a bench or
    an example; bazel/rust_targets.bzl), one test for each crate."""
    checker = checker_program(name, main)
    for crate, targets in RUST_TARGETS.items():
        _run(
            "%s/%s" % (name, crate.replace("/", "+")),
            checker,
            [argument.format(crate = crate) for argument in args] + [
                ("--test-target=" if test_target else "--target=") + path
                for path, test_target in targets.items()
            ],
            ["//%s:check_srcs_rs" % crate],
        )
