# bae-macos

Native macOS app for bae: SwiftUI views in an AppKit app shell. An
`NSApplicationDelegate` owns startup, the main menu is an `NSMenu` built at
launch, and each window is an `NSWindow` hosting a SwiftUI root view.

## Requirements

- macOS 14.0+
- Xcode 26+
- Rust toolchain with `aarch64-apple-darwin` target
- FFmpeg from the bae-ffmpeg fork (`./scripts/setup-ffmpeg.sh` from the repo
  root) -- bae links these prebuilt libs, not a system/Homebrew ffmpeg
- xcodegen (`brew install xcodegen`)

Install the Rust target if you haven't:

    rustup target add aarch64-apple-darwin

## Shared package

The data/service/domain layer and the generated bridge bindings live in the
`BaeKit` Swift package at the repo root; the iOS app uses its launch
pieces. The app depends on it as a local package (`packages.BaeKit:
../../BaeKit` in `bae/project.yml`), so a single `import BaeKit` brings both
the shared layer and the re-exported bridge types. `build-macos.sh` produces the package's inputs: it installs the macOS
uniffi bindings into `apps/BaeKit/Sources/BaeBridge` and writes the macOS slice of
the `apps/BaeKit/Frameworks/BaeBridgeFFI.xcframework` binary target, keeping any
iOS slices `build-ios.sh` wrote. `run.sh` and `test.sh` call
`ensure-bridge.sh` before xcodebuild: xcodebuild resolves packages before the
scheme pre-action can build the bridge, so on a checkout with no xcframework
the bridge is built first (and `--skip-rust` fails there, naming the fix).

## Build

All commands run from the repo root.

1. Build the Rust FFI bridge and install its outputs into BaeKit:

       ./bae-bridge/build-macos.sh

2. Generate the Xcode project:

       cd apps/bae-macos/bae
       xcodegen
       cd ../..

3. Open in Xcode:

       open apps/bae-macos/bae/bae.xcodeproj

## Running

**Debug** (default): `Cmd+R` in Xcode. Swift code is unoptimized with debug symbols.

**Release**: Product > Scheme > Edit Scheme > Run > Build Configuration > Release, then `Cmd+R`. Or from the command line:

    xcodebuild -project apps/bae-macos/bae/bae.xcodeproj -scheme bae -configuration Release build

The Xcode build runs `build-macos.sh` for the same configuration: Debug builds the Rust bridge in debug with the `test-keyring` and `memory-storage` features, Release builds it with `--release` and without them. Both add `dev-reset`, because every build is a dev build unless the release workflow sets `BAE_RELEASE_BUILD=1`: a dev build accepts `--dev-reset` and never updates itself, and the release build (the notarized release) updates itself and has no `--dev-reset`. Debug and Release name only how the compiler builds the app.

## Tests

Each test target is in `apps/bae-macos/bae/BUILD.bazel`, and `--test_filter` names
the Swift test type whose tests run:

    builds bazel test //apps/bae-macos/bae:baeTests --test_filter=<Class>     # tests that open no window
    builds bazel test //apps/bae-macos/bae:baeAppTests --test_filter=<Class>  # tests of the windows, in a started bae
    builds bazel test //apps/bae-macos/bae:GridAppTests --test_filter=<Class> # one folder's tests of the windows

`baeAppTests` builds all fifteen test modules of the windows, so an agent that
runs one class names the target of the class's module: the folder of
`TestModules/baeAppTests/` that holds it (`//apps/bae-macos/bae:<folder>`), or
`//apps/bae-macos/bae:baeAppTestsRoot` for a class in the folder itself. Only a run
of the whole bundle, and the groups that spread it over the Macs
(`baeAppTests_1` to `baeAppTests_4`), name `baeAppTests`.

A UI test (baeUITests) launches the app, then clicks and types in its windows
with the OS's input. Only the few launch smoke tests are UI tests. The tests of
the app's windows and menus run inside a bae that is already started, in a window
of their own, driven by events sent to that window (baeAppTests, and the six
bundles that need a bae of their own, baeAppPlayingTests, baeAppClosingTests,
baeAppShortLibraryTests, baeAppLibraryChangeTests, baeAppAlbumLeavesTests and
baeAppStorageTests, whose library has storage that the app keeps in memory).
NativeLink runs a target that opens windows only on a Mac whose screen is free.

## Formatting

Swift code is formatted with [swift-format](https://github.com/swiftlang/swift-format), which ships with Xcode (run via `xcrun swift-format`). The pre-commit hook formats `apps/bae-macos/bae/bae/` automatically. Config is in `.swift-format`.

## Data

The app discovers libraries from `~/.bae/libraries/`. Run the app first to create or import a library if you don't have one.

## Resetting the dev library

`scripts/reset-bae.py` wipes this Mac's bae state and recreates one library from
`~/.config/bae-dev/profile.toml` (mode 600, never committed; the script's
docstring lists its fields). It shows the plan and, on confirmation, quits the
running app and empties the profile's S3 bucket itself with boto3 (`pip
install boto3`): it aborts every unfinished upload in the bucket and deletes
every object in it, whatever wrote them, 1,000 keys per request, and prints
how many of each went. Any failure there stops the script before the app
launches. A versioned bucket keeps the deleted objects' earlier versions. It
then launches the dev build that `builds bazel run //apps/bae-macos:person-app` installed (or the build the script's `--app` names) with
`--dev-reset <profile>`. Before any library opens, the app removes every library
the way Remove Library does, deletes their saved restore codes, deletes
`~/.bae`, then creates the profile's library and sets its Discogs token,
metadata preferences and S3 storage. Any failure stops the reset and shows on
the welcome screen; Console logs each step under the `DevReset` category.
The release build, which the release workflow makes, doesn't contain `--dev-reset`; every other build does, Release configuration included.
