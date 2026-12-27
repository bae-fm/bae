# bae-macos

Use these commands to build, run and test the Mac app from the repository root.
The app requires macOS 15 or later. Bazel builds the Swift modules and BaeKit,
generates the Rust bridge bindings and fetches the native libraries.

## Build and run

Build the development app that hosts the tests.

```sh
builds-next bazel build //apps/bae-macos/bae:bae
```

Install the local release and open it. The local release is the signed
development app, optimized, with no LTO: each Rust crate compiles in its own
action, which takes less time than the shipped release's LTO. The install
uses the development provisioning profile for `fm.bae.desktop`.

```sh
builds-next bazel run //apps/bae-macos:install-local-release
open "$HOME/Applications/bae-test/bae.app"
```

The app finds its libraries in `~/.bae/libraries/`. Use the app to create or
import a library.

## Tests

Name the Swift test type with `--test_filter`. The first command runs a unit
test type. The second runs a test type inside the app.

```sh
builds-next bazel test //apps/bae-macos/bae:baeTests --test_filter=StorageToolbarTests
builds-next bazel test //apps/bae-macos/bae:GridAppTests --test_filter=LibraryDetailSwitchTests
```

For a window test under `TestModules/baeAppTests`, use the target named for its
module folder. Use `baeAppTestsRoot` for a file directly in `baeAppTests`.
`builds-next` runs a test that opens windows where a display is free.

## Resetting the dev library

`scripts/reset-bae.py` wipes this Mac's bae state and recreates one library from
`~/.config/bae-dev/profile.toml` (mode 600, never committed; the script's
docstring lists its fields). It shows the plan and, on confirmation, quits the
running app and empties the profile's S3 bucket itself with boto3, which uv
gets for the script (`brew install uv`): it aborts every unfinished upload in
the bucket and deletes every object in it, whatever wrote them, 1,000 keys per
request, and prints how many of each went. Any failure there stops the script
before the app launches. A versioned bucket keeps the deleted objects' earlier versions. It
then launches the dev build that `builds-next bazel run //apps/bae-macos:install-local-release` installed (or the build the script's `--app` names) with
`--dev-reset <profile>`. Before any library opens, the app removes every library
the way Remove Library does, deletes their saved restore codes, deletes
`~/.bae`, then creates the profile's library and sets its Discogs token,
metadata preferences and S3 storage. Any failure stops the reset and shows on
the welcome screen; Console logs each step under the `DevReset` category.
