"""The files bae's checks read, by kind, as filegroups of every package.

A Bazel glob stops at a package's boundary, so each package declares its own
files of each kind it holds (`check_srcs()`, which every BUILD file calls),
and bazel/srcs gathers them over every package as `//bazel/srcs:<kind>`
(`check_srcs_aggregates()`). A check depends on its packages' filegroups of the
kinds it reads (scripts/checks.bzl), so `rdeps` of a changed file reaches every
check that reads it, and a change to a file of another package or kind reruns
no check. The root package holds only its own filegroups, so a file deleted
there, which reaches the root package's every target, reaches only the checks
of the kinds it holds.

bazel/check_packages.bzl names each package and the kinds it holds;
tools/bazel-gen/check_packages.py writes it, and `bazel run //:format`
rewrites it on every call.
"""

load("//bazel:check_packages.bzl", "PACKAGES")

# Each kind of file a check reads, as globs within a package.
KINDS = {
    "any": ["**"],
    "astro": ["**/*.astro"],
    "bazel": [
        "**/BUILD.bazel",
        "**/*.MODULE.bazel",
        "**/*.bzl",
    ],
    "c": ["**/*.c"],
    # Cargo's manifests and lockfiles.
    "cargo": [
        "**/Cargo.lock",
        "**/Cargo.toml",
    ],
    "cc": ["**/*.cc"],
    "cpp": ["**/*.cpp"],
    "cs": ["**/*.cs"],
    "csproj": ["**/*.csproj"],
    "css": ["**/*.css"],
    "editorconfig": ["**/.editorconfig"],
    "gradle": ["**/*.gradle"],
    "h": ["**/*.h"],
    "hpp": ["**/*.hpp"],
    "html": ["**/*.html"],
    "java": ["**/*.java"],
    "js": ["**/*.js"],
    "json": ["**/*.json"],
    "kt": ["**/*.kt"],
    "kts": ["**/*.kts"],
    "lock": ["**/*.lock"],
    "md": ["**/*.md"],
    "mjs": ["**/*.mjs"],
    "ps1": ["**/*.ps1"],
    "py": ["**/*.py"],
    "rb": ["**/*.rb"],
    "rs": ["**/*.rs"],
    "scss": ["**/*.scss"],
    "sh": ["**/*.sh"],
    "sql": ["**/*.sql"],
    "swift": ["**/*.swift"],
    "swift_format": ["**/.swift-format"],
    "toml": ["**/*.toml"],
    "ts": ["**/*.ts"],
    "tsx": ["**/*.tsx"],
    "txt": ["**/*.txt"],
    "xaml": ["**/*.xaml"],
    "xcstrings": ["**/*.xcstrings"],
    "xml": ["**/*.xml"],
    "yml": ["**/*.yml", "**/*.yaml"],
}

# The paths that the repository's .gitignore files ignore, as globs from the
# top of the repository, git's own folder, and the folders builds writes. No
# check reads them: they are build output, generated files and local settings,
# which differ from checkout to checkout. .bazelignore hides the largest build
# folders from Bazel altogether. tools/bazel-gen/check_packages.py fails when a
# tracked file lies inside them.
IGNORED = [
    ".git",
    ".git/**",
    # `builds shots harness` writes agent-instructions' code into these, with a
    # .gitignore of its own, and agent-instructions checks that code.
    "apps/bae-ios/bae/shots-harness/**",
    "apps/bae-macos/bae/shots-harness/**",
    "**/.worktrees/**",
    "**/.rustup/**",
    "target-windows/**",
    "target-iso/**",
    "**/*.rs.bk",
    "tools/typed-lints/built",
    "tools/typed-lints/built/**",
    "**/.idea/**",
    "**/.vscode/**",
    "**/.claude/**",
    "**/.cursor/**",
    "**/*.swp",
    "**/*.swo",
    "**/.DS_Store",
    "**/Thumbs.db",
    "**/node_modules/**",
    "website/dist/**",
    "website/.astro/**",
    "website/.vercel",
    "website/.vercel/**",
    "website/src/generated/**",
    "website/npm-debug.log*",
    "website/yarn-debug.log*",
    "website/yarn-error.log*",
    "website/pnpm-debug.log*",
    "website/.env.production",
    "website/.env*.local",
    "**/.env",
    "plants/**",
    "apps/BaeKit/Sources/BaeBridge/bae_bridge_*.swift",
    "apps/BaeKit/Frameworks",
    "apps/BaeKit/Frameworks/**",
    "apps/BaeKit/.swiftpm/**",
    "apps/BaeKit/Package.resolved",
    "apps/bae-macos/bae/bae.xcodeproj/**",
    "apps/bae-macos/bae/bae/Info.plist",
    "bae-bridge/swift-bindings/**",
    "bae-bridge/swift-bindings-macos/**",
    "apps/bae-macos/bae/bae/Core.xcstrings",
    "apps/BaeKit/Sources/BaeKit/Resources/Core.xcstrings",
    "bae-bridge/loc/generated/**",
    "apps/BaeKit/Sources/BaeKit/Generated/**",
    "apps/bae-android/app/generated/**",
    "apps/bae-android/app/src/main/res/values/core_strings.xml",
    "apps/bae-android/app/src/main/res/values-*/core_strings.xml",
    "apps/bae-macos/bae/Signing.local.xcconfig",
    "apps/bae-macos/bae/Features.xcconfig",
    "**/buildServer.json",
    "apps/bae-macos/bae/.compile",
    "apps/bae-macos/bae/.compile/**",
    "apps/bae-ios/bae/bae.xcodeproj/**",
    "bae-bridge/swift-bindings-ios/**",
    "apps/bae-ios/bae/Features.xcconfig",
    "bae-bridge/kotlin-bindings-full/**",
    "bae-bridge/kotlin-bindings-baeium/**",
    "apps/bae-android/app/src/main/jniLibs/**",
    "apps/bae-android/debug-symbols",
    "apps/bae-android/debug-symbols/**",
    "apps/bae-android/local.properties",
    "bae-bridge/csharp-bindings-full/**",
    "bae-bridge/csharp-bindings-baeium/**",
    "apps/bae-macos/bae/bae/oauth-creds.json",
    "apps/bae-ios/bae/bae/oauth-creds.json",
    "apps/bae-android/app/src/full/assets/oauth-creds.json",
    "apps/bae-android/build/**",
    "apps/bae-macos/bae/build/**",
    "plans/**",
    "samples/**",
    "CLAUDE.md",
    "AGENTS.md",
    "**/*.profraw",
    "apps/bae-android/.kotlin/**",
    "apps/bae-ios/.build/**",
    "**/__pycache__/**",
    "design/system/components/bundle.js",
    "design/system/components/bundle.css",
    "design/mocks/scratch.*.dc.html",
    "bazel/swift-deps/.build/**",
    "apps/bae-avalonia/**/bin",
    "apps/bae-avalonia/**/bin/**",
    "apps/bae-avalonia/**/obj",
    "apps/bae-avalonia/**/obj/**",
    "apps/bae-avalonia/**/.vs/**",
    "apps/bae-avalonia/**/*.user",
    "core/bae-app-base/target",
    "core/bae-app-base/target/**",
    "core/bae-app-base/screenshots",
    "core/bae-app-base/screenshots/**",
    "design/mocks/**/ds/**",
    "design/system/**/tokens.css",
]

# Folders under an ignored path whose files git tracks all the same.
TRACKED_UNDER_IGNORED = [
    "plans/blog",
]

def _within(patterns, package):
    """The repository-wide globs in `patterns` that reach into `package`, as
    globs within it."""
    within = []
    for pattern in patterns:
        if pattern.startswith("**/") or package == "":
            within.append(pattern)
        elif pattern.startswith(package + "/"):
            within.append(pattern[len(package) + 1:])
    return within

def check_srcs():
    """Declares `check_srcs_<kind>` for each kind of file the package holds:
    its files of that kind that git does not ignore. It fails when
    bazel/check_packages.bzl names other kinds for the package, since the
    aggregates read that list."""
    package = native.package_name()
    ignored = _within(IGNORED, package)
    tracked_folders = _within(TRACKED_UNDER_IGNORED, package)
    held = []
    for kind, patterns in KINDS.items():
        srcs = native.glob(patterns, exclude = ignored, allow_empty = True)
        for folder in tracked_folders:
            srcs += native.glob([folder + "/" + pattern for pattern in patterns], allow_empty = True)
        if not srcs:
            continue
        held.append(kind)
        native.filegroup(
            name = "check_srcs_" + kind,
            srcs = srcs,
            visibility = ["//visibility:public"],
        )
    if sorted(held) != sorted(PACKAGES.get(package, [])):
        fail("bazel/check_packages.bzl lists the kinds %s for //%s, which holds %s: run bazel run //tools/bazel-gen:check_packages" % (
            PACKAGES.get(package),
            package,
            held,
        ))

def check_srcs_aggregates():
    """Declares a filegroup for each kind: the files of that kind in every
    package."""
    for kind in KINDS:
        native.filegroup(
            name = kind,
            srcs = [
                "//%s:check_srcs_%s" % (package, kind)
                for package, held in PACKAGES.items()
                if kind in held
            ],
            visibility = ["//visibility:public"],
        )
