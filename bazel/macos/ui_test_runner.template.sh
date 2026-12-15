#!/bin/bash
# Runs a macOS UI test bundle under `bazel test`, as xcodebuild runs one that
# it built: the bundle runs in a copy of Xcode's XCTRunner app, which XCTest
# uses to drive the app under test. rules_apple's own macOS runner runs unit
# test bundles alone. The rule fills in the %(name)s values
# (bazel/macos/ui_test_runner.bzl).
#
# --test_filter=<Type>[/<test>] runs one test type or test; a name with a
# leading - skips it.
set -euo pipefail

if [[ -n "${TEST_PREMATURE_EXIT_FILE:-}" ]]; then
    touch "$TEST_PREMATURE_EXIT_FILE"
fi

test_bundle="%(test_bundle_path)s"
app="%(test_host_path)s"
post_action="%(post_action)s"

root="$(mktemp -d "${TEST_TMPDIR:-${TMPDIR:-/tmp}}/ui_test.XXXXXX")"
trap 'rm -rf "$root"' EXIT

# Each bundle as a folder: rules_apple hands either one as a folder or as a zip.
unpack() {
    if [[ "$1" == *.zip ]]; then
        unzip -qq -d "$root" "$1"
    else
        cp -R "$1" "$root"
    fi
}
unpack "$test_bundle"
unpack "$app"
bundle_name="$(basename "${test_bundle%.*}")"
app_name="$(basename "${app%.*}")"
chmod -R u+w "$root"

# The runner: Xcode's XCTRunner, renamed for the bundle, with the bundle in its
# PlugIns. Xcode makes it the same way at build-for-testing. Signed ad hoc, as
# apps/bae-macos/test.sh signs Xcode's: a copy of an Apple-signed app whose contents
# changed fails Gatekeeper's check and never launches.
developer="${DEVELOPER_DIR:-$(xcode-select -p)}"
runner="$root/$bundle_name-Runner.app"
cp -R "$developer/Platforms/MacOSX.platform/Developer/Library/Xcode/Agents/XCTRunner.app" "$runner"
chmod -R u+w "$runner"
mv "$runner/Contents/MacOS/XCTRunner" "$runner/Contents/MacOS/$bundle_name-Runner"
# XCTRunner also has an arm64e slice, which macOS launches on Apple silicon,
# and an arm64e process cannot load the arm64 bundle. Keep only the slice of
# the destination's architecture.
lipo "$runner/Contents/MacOS/$bundle_name-Runner" -thin "$(uname -m)" \
    -output "$runner/Contents/MacOS/$bundle_name-Runner"
runner_id="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$root/$bundle_name.xctest/Contents/Info.plist").xctrunner"
plutil -replace CFBundleExecutable -string "$bundle_name-Runner" "$runner/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string "$runner_id" "$runner/Contents/Info.plist"
plutil -replace CFBundleName -string "$bundle_name-Runner" "$runner/Contents/Info.plist"
mkdir -p "$runner/Contents/PlugIns"
mv "$root/$bundle_name.xctest" "$runner/Contents/PlugIns/"
codesign --force --sign - --timestamp=none "$runner"

escape() {
    local text=${1//&/&amp;}
    text=${text//</&lt;}
    text=${text//>/&gt;}
    printf '%s' "$text"
}

# The test filter's names, as xctestrun's lists of tests to run and to skip.
only=()
skip=()
IFS=, read -ra names <<<"${TESTBRIDGE_TEST_ONLY:-%(test_filter)s}"
for name in ${names[@]+"${names[@]}"}; do
    if [[ "$name" == -* ]]; then
        skip+=("<string>$(escape "${name:1}")</string>")
    else
        only+=("<string>$(escape "$name")</string>")
    fi
done
filters=""
if ((${#only[@]})); then
    filters+="<key>OnlyTestIdentifiers</key><array>${only[*]}</array>"
fi
if ((${#skip[@]})); then
    filters+="<key>SkipTestIdentifiers</key><array>${skip[*]}</array>"
fi

# The app's environment: the test's, from the rule's env.
app_env=""
IFS=, read -ra pairs <<<"%(test_env)s"
for pair in ${pairs[@]+"${pairs[@]}"}; do
    app_env+="<key>$(escape "${pair%%=*}")</key><string>$(escape "${pair#*=}")</string>"
done

xctestrun="$root/tests.xctestrun"
cat >"$xctestrun" <<XCTESTRUN
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>$bundle_name</key>
  <dict>
    <key>IsUITestBundle</key><true/>
    <key>IsXCTRunnerHostedTestBundle</key><true/>
    <key>ProductModuleName</key><string>$bundle_name</string>
    <key>TestBundlePath</key><string>__TESTHOST__/Contents/PlugIns/$bundle_name.xctest</string>
    <key>TestHostBundleIdentifier</key><string>$runner_id</string>
    <key>TestHostPath</key><string>__TESTROOT__/$bundle_name-Runner.app</string>
    <key>UITargetAppPath</key><string>__TESTROOT__/$app_name.app</string>
    <key>UITargetAppEnvironmentVariables</key><dict>$app_env</dict>
    <key>TestingEnvironmentVariables</key>
    <dict>
      <key>DYLD_FRAMEWORK_PATH</key><string>__PLATFORMS__/MacOSX.platform/Developer/Library/Frameworks</string>
      <key>DYLD_LIBRARY_PATH</key><string>__PLATFORMS__/MacOSX.platform/Developer/usr/lib</string>
    </dict>
    $filters
  </dict>
</dict>
</plist>
XCTESTRUN

export TEST_XCRESULT_BUNDLE_PATH="$TEST_UNDECLARED_OUTPUTS_DIR/tests.xcresult"
export TEST_LOG_FILE="$root/test.log"
rm -rf "$TEST_XCRESULT_BUNDLE_PATH"
status=0
xcodebuild test-without-building \
    -destination "platform=macOS,arch=$(uname -m)" \
    -resultBundlePath "$TEST_XCRESULT_BUNDLE_PATH" \
    -xctestrun "$xctestrun" \
    "$@" 2>&1 | tee -i "$TEST_LOG_FILE" || status=$?

TEST_EXIT_CODE=$status "$post_action"

rm -f "${TEST_PREMATURE_EXIT_FILE:-/nonexistent}"
