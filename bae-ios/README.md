# bae-ios

The iOS skeleton: start-up and release machinery, not a UI. Launch starts
telemetry (`BaeDiagnostics.configure`), crash reporting
(`BaeCrashReporting.configure`), bae's directory, the host and the keychain,
and one screen shows the sheep, the wordmark, and either the step that stopped
the launch or what the host's library listing returned. Each phone screen
that this app adds matches its iOS board (`design/mocks/ios.*.dc.html`), not
the Android app's screen.

## Setting up the Xcode project

Install [xcodegen](https://github.com/yonaskolb/XcodeGen):

```sh
brew install xcodegen
```

Build the Rust bridge (installs the iOS bindings and the xcframework into the
shared BaeKit package), then generate the Xcode project:

```sh
./bae-bridge/build-ios.sh
cd bae-ios/bae
xcodegen generate
open bae.xcodeproj
```

## Running the tests

The UI tests are in `bae/baeUITests`: they launch the app as it ships and read
its screen. `test.sh` builds the bridge, generates the project and builds the
app and its tests, then runs them on the booted simulator whose id is in
`BUILDS_SIMULATOR`:

```sh
BUILDS_SIMULATOR=<device id> ./bae-ios/test.sh [<Type>[/<test>] ...]
```

An app build of a change to the app, BaeKit or the bridge builds them, and
`builds app-build bae <branch> --test <Type>` runs a test type on the
simulator that builds sets up.

## Shared package

The generated bridge bindings and the launch pieces the app uses live in the
`BaeKit` Swift package at the repo root, shared with the macOS app. The app
depends on it as a local package (`packages.BaeKit: ../../BaeKit` in
`bae/project.yml`), so a single `import BaeKit` brings both the shared layer
and the re-exported bridge types. `build-ios.sh` installs the iOS uniffi
bindings into `BaeKit/Sources/BaeBridge` and writes the iOS slices of the
`BaeKit/Frameworks/BaeBridgeFFI.xcframework` binary target, keeping any macOS
slice `build-macos.sh` wrote.
