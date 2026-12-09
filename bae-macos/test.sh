#!/usr/bin/env bash
# Runs the macOS app's tests: with no names and no `--bundle`, the unit tests
# (baeTests, which open no window) and the UI tests (baeUITests); with `--bundle` and no names, every test of
# that bundle alone; with names, only the named Swift test types (`Type` or
# `Type/test`) of baeTests, or of the bundle `--bundle` names. Fails
# when a name ran no tests: xcodebuild passes a filter that matches nothing, such as a
# file name.
#
# A run builds only the scheme of the bundle it runs: the `bae` scheme (the app,
# baeTests and baeUITests) in the unsigned tree, or with `--bundle baeShots`
# the `baeShots` scheme (the screenshot scenes) in the shots tree
# (scripts/xcode-trees.sh). Each scheme compiles the app in its own tree, so a
# run that compiled both would take twice as long as one that compiles the
# scheme it runs.
#
# `--build-only` compiles that scheme and stops, running nothing: the check
# after a change to a bridge shape or Swift code, which `run.sh` alone misses
# because it never builds the test target. `.app-build`'s `macos-tests` step
# compiles the `bae` scheme with it, and its `macos-shots-tests` step the
# `baeShots` scheme, for a change to the scenes.
#
# `--run-only` runs the tests a `--build-only` run already built, without
# compiling anything: the `macos-tests-run` step of `.app-build` follows the
# `macos-tests` step with it.
#
# Every test has a minute to finish (`-test-timeouts-enabled`): a test that
# runs past it is killed, reported failed by name, and the run goes on with the
# rest. XCTest rounds an allowance up to whole minutes, so 60 is the least there
# is. A test that legitimately needs longer sets `executionTimeAllowance` itself
# (the UI tests would, in `setUp`).
#
# `--bundle baeShots` (after the action flag) names the tests of the shot
# scenes' bundle instead: `builds app-build --test <Class>` builds that bundle
# with the `macos-shots-tests` step and runs a class declared under
# bae-macos/bae/baeShots through `--run-only` (`.app-build`'s `test mac:shots`
# line), since the `bae` scheme never runs that bundle and the `macos-tests`
# step never builds it.
# `--bundle baeAppTests` names the tests that open or use a window (the album
# grid's motion tests, and the focus, key, click, menu and accessibility tests),
# which run inside one fully started bae of the `baeApp` scheme, each in a
# window of its own on a virtual display: `builds app-build --test <Class>` runs
# a class declared under
# bae-macos/bae/baeAppTests through it (`.app-build`'s `test mac:app` line), on
# a build host only. Before the run this script writes the library the host
# opens under /tmp/bae-app-tests: 40 albums of 8 tracks, the oldest of 60, and
# a watched folder of 200 import candidates.
# `--bundle baeAppPlayingTests`, `--bundle baeAppClosingTests`, `--bundle
# baeAppShortLibraryTests` and `--bundle baeAppLibraryChangeTests` name the tests
# that need a bae of their own: the first opens on a library playing an album
# and restores its playback (the `baeAppPlaying` scheme and the `test
# mac:app-playing` line), the second closes its library (the `baeApp` scheme and
# the `test mac:app-closing` line), the third opens a library of the first six of
# those albums, a list shorter than two screens (the `baeAppShortLibrary` scheme
# and the `test mac:app-short` line), and the fourth needs a library the other
# tests cannot share, which it changes, such as by deleting an album, or which
# holds an album that several artists share or an album of twelve discs (the
# `baeApp` scheme and the `test mac:app-library-change` line).
# `--bundle baeUITests` names the UI tests, which the `bae` scheme builds with
# baeTests: `builds app-build --test <Class>` runs a class declared under
# bae-macos/bae/baeUITests through it (`.app-build`'s `test mac:ui` line), on a
# build host only, since the UI tests open the app's windows.
#
# Usage: bae-macos/test.sh [--bridge-built] [--build-only | --run-only] [--bundle baeTests|baeAppTests|baeAppPlayingTests|baeAppClosingTests|baeAppShortLibraryTests|baeAppLibraryChangeTests|baeUITests|baeShots] [<Type>[/<test>] ...]
set -euo pipefail

# --bridge-built: the app build's bridge step built the bridge already
# (`.app-build`'s macos-bridge and ios-bridge steps), so this run builds no
# bridge of its own.
BRIDGE_BUILT=false
if [[ "${1:-}" == "--bridge-built" ]]; then
    BRIDGE_BUILT=true
    shift
fi

ACTION=test
if [[ "${1:-}" == "--build-only" ]]; then
    ACTION=build-for-testing
    shift
elif [[ "${1:-}" == "--run-only" ]]; then
    ACTION=test-without-building
    shift
fi

BUNDLE_NAME=baeTests
BUNDLE_NAMED=false
if [[ "${1:-}" == "--bundle" ]]; then
    BUNDLE_NAMED=true
    case "${2:-}" in
    baeTests) ;;
    baeAppTests) BUNDLE_NAME=baeAppTests ;;
    baeAppPlayingTests) BUNDLE_NAME=baeAppPlayingTests ;;
    baeAppClosingTests) BUNDLE_NAME=baeAppClosingTests ;;
    baeAppShortLibraryTests) BUNDLE_NAME=baeAppShortLibraryTests ;;
    baeAppLibraryChangeTests) BUNDLE_NAME=baeAppLibraryChangeTests ;;
    baeUITests) BUNDLE_NAME=baeUITests ;;
    baeShots) BUNDLE_NAME=baeShots ;;
    *)
        echo "--bundle takes baeTests, baeAppTests, baeAppPlayingTests, baeAppClosingTests, baeAppShortLibraryTests, baeAppLibraryChangeTests, baeUITests or baeShots" >&2
        exit 2
        ;;
    esac
    shift 2
fi

if [[ "$ACTION" == build-for-testing && $# -ne 0 ]]; then
    echo "--build-only takes no test names" >&2
    exit 2
fi

cd "$(dirname "$0")/.."
./scripts/build-layout.sh
source scripts/xcode-trees.sh
source scripts/token.sh

# The project lists the test files that existed when it was last generated, so
# generate it from project.yml now: a test file added since would not be built
# and would never run. The test bundles compile builds' shots harness, so write
# it first.
builds shots harness mac --into bae-macos/bae/shots-harness
(cd bae-macos/bae && token xcodegen)

# The scheme's pre-action rebuilds the bridge with these features; unset, it
# would build its full-feature default anyway, so name it to match run.sh.
export BAE_BRIDGE_FEATURES="${BAE_BRIDGE_FEATURES:-oauth-providers,cloudkit,cast}"

ONLY_TESTING=()
for name in "$@"; do
    ONLY_TESTING+=("-only-testing:$BUNDLE_NAME/$name")
done

# A run that names its bundle and no tests runs that bundle alone. The
# `macos-tests-run` step runs baeTests; the UI tests run in CI
# and in a plain `test.sh` run (the `macos-tests-all` step).
if [[ "$ACTION" != build-for-testing && ${#ONLY_TESTING[@]} -eq 0 ]]; then
    if [[ "$BUNDLE_NAMED" == true ]]; then
        ONLY_TESTING=("-only-testing:$BUNDLE_NAME")
    elif [[ "$ACTION" == test-without-building ]]; then
        ONLY_TESTING=("-only-testing:baeTests")
    fi
fi

# BAE_TEST_RESULTS names a folder that keeps the run's result bundle, such as
# CI's, which uploads it when a test fails; any other run removes its own.
if [[ -n "${BAE_TEST_RESULTS:-}" ]]; then
    RESULTS="$BAE_TEST_RESULTS"
    mkdir -p "$RESULTS"
else
    RESULTS="$(mktemp -d)"
    trap 'rm -rf "$RESULTS"' EXIT
fi
BUNDLE="$RESULTS/$BUNDLE_NAME.xcresult"

# Each scheme's pre-action would build the bridge again (cargo's checks of four
# builds, the generators, the staticlib copy), so build it once here and tell
# both xcodebuilds to skip their pre-action. A run that only runs tests builds
# nothing.
if [[ "$ACTION" != test-without-building && "$BRIDGE_BUILT" == false ]]; then
    CONFIGURATION=Debug ./bae-macos/prepare-build.sh
fi

# The bundle is the first argument: baeTests and baeUITests build
# and run the `bae` scheme (which holds both) in the unsigned tree, and baeShots the
# `baeShots` scheme in the shots tree.
xcodebuild_tests() {
    local scheme tree index=("${XCODE_INDEXED_ARGS[@]}")
    case "$1" in
    baeTests | baeUITests) scheme=bae tree=("${XCODE_MACOS_UNSIGNED_ARGS[@]}") ;;
    baeAppTests | baeAppClosingTests | baeAppLibraryChangeTests) scheme=baeApp tree=("${XCODE_MACOS_UNSIGNED_ARGS[@]}") ;;
    baeAppPlayingTests) scheme=baeAppPlaying tree=("${XCODE_MACOS_UNSIGNED_ARGS[@]}") ;;
    baeAppShortLibraryTests) scheme=baeAppShortLibrary tree=("${XCODE_MACOS_UNSIGNED_ARGS[@]}") ;;
    baeShots)
        scheme=baeShots tree=("${XCODE_MACOS_SHOTS_ARGS[@]}")
        index=(${XCODE_INDEX_ARGS[@]+"${XCODE_INDEX_ARGS[@]}"})
        ;;
    esac
    shift
    xcodebuild -project bae-macos/bae/bae.xcodeproj -scheme "$scheme" -configuration Debug \
        CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO \
        "${tree[@]}" "${XCODE_MACOS_PACKAGES_ARGS[@]}" ${XCODE_JOBS_ARGS[@]+"${XCODE_JOBS_ARGS[@]}"} ${index[@]+"${index[@]}"} \
        -scmProvider system -disablePackageRepositoryCache -skipPackageUpdates \
        -disableAutomaticPackageResolution BAE_SKIP_RUST_BRIDGE=YES "$@"
}

# Xcode makes the UI tests' runner by copying its own XCTRunner app, which Apple
# signed, and adding the test bundle, its frameworks and an Info.plist. With
# signing off it never signs the result, so the runner's signature no longer
# matches its contents. Files built on the person's Mac carry macOS's
# provenance mark, so Gatekeeper checks the runner as it launches, finds an
# Apple-signed app whose contents changed, and holds it at a prompt saying it is
# damaged: the runner never gets past dyld, and xcodebuild reports it "hung
# before establishing connection". Signed ad hoc, as the linker signs bae.app,
# the runner launches.
#
# Once an Apple-signed runner has been launched, macOS refuses codesign's writes
# into it ("System Policy: codesign deny file-write-create" in the unified log),
# so the runner is deleted before the build and Xcode's fresh copy is signed.
UI_TEST_RUNNER="$XCODE_MACOS_UNSIGNED_TREE/Build/Products/Debug/baeUITests-Runner.app"

status=0
if [[ "$ACTION" != test-without-building ]]; then
    if [[ "$BUNDLE_NAME" == baeShots ]]; then
        xcodebuild_tests baeShots build-for-testing
    elif [[ "$BUNDLE_NAME" == baeApp*Tests ]]; then
        # Every scheme of the started bae, since each runs the bundles it
        # names.
        xcodebuild_tests baeAppTests build-for-testing
        xcodebuild_tests baeAppPlayingTests build-for-testing
        xcodebuild_tests baeAppShortLibraryTests build-for-testing
    else
        rm -rf "$UI_TEST_RUNNER"
        xcodebuild_tests baeTests build-for-testing
        codesign --force --sign - "$UI_TEST_RUNNER"
    fi
fi
# The `baeApp` scheme starts the host app on a fresh home and the library
# written here (bae-macos/bae/project.yml), which the bundle's tests read and
# none writes, but the playing bundle's Previous test, which moves playback and
# so leaves its other tests to read the playing track from the bar: 40 albums of
# 8 tracks, the oldest of 60, each with a cover of one flat colour. The bundle that plays an
# album adds one, a CUE image of 40 tracks paused five seconds into the 38th,
# which has two seconds of pregap and follows a track of three. The short
# library's bundle keeps the first six albums alone, two rows of cards at each
# window size of the grid tests. The library-change bundle credits one album to
# three artists and four albums to a fourth, and adds an album of twelve discs,
# 147 tracks in all, older than the 40. Every bundle but the playing one
# adds a watched folder of 200 import candidates, each stored state in turn.
if [[ "$ACTION" != build-for-testing && "$BUNDLE_NAME" == baeApp*Tests ]]; then
    rm -rf /tmp/bae-app-tests
    mkdir -p /tmp/bae-app-tests/home
    python3 - /tmp/bae-app-tests "$BUNDLE_NAME" <<'PYTHON'
import json
import os
import struct
import sys
import wave
import zlib

root, bundle = sys.argv[1], sys.argv[2]
folder = root


def flat_png(path, red, green, blue):
    """A 64 by 64 picture of one colour, which the grid's pixel checks know
    from the album's number (`GridMotionChecks.fixtureColour`)."""
    row = b"\x00" + bytes([red, green, blue]) * 64

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    with open(path, "wb") as file:
        file.write(b"\x89PNG\r\n\x1a\n")
        file.write(chunk(b"IHDR", struct.pack(">IIBBBBB", 64, 64, 8, 2, 0, 0, 0)))
        file.write(chunk(b"IDAT", zlib.compress(row * 64)))
        file.write(chunk(b"IEND", b""))


def cover(index):
    # Distinct colours, none near the page, the panel or the text.
    path = f"{folder}/cover-{index:02d}.png"
    flat_png(path, 40 + index * 53 % 190, 60 + index * 97 % 170, 90 + index * 29 % 150)
    return path


albums = [
    {
        "title": f"Album {index:02d}",
        "cover": cover(index),
        "artists": ["Artist"],
        # The oldest album has tracks enough for a detail taller than any
        # window of the grid tests.
        "tracks": [
            f"Album {index:02d} Track {track}"
            for track in range(1, 61 if index == 0 else 9)
        ],
    }
    for index in range(40)
]
# The import list tests read one watched folder of 200 candidates, each
# state of Found's in turn, with no files on disk: enough rows to page, scroll
# and select all.
states = [
    "not_looked_up",
    "needs_you",
    "identified",
    "unmatched",
    "lookup_error",
    "error",
    "import_error",
]
candidates = [
    {
        "folder": f"Release {index:03d}",
        "tracks": ["01 Track.flac", "02 Track.flac"],
        "state": states[index % len(states)],
    }
    for index in range(200)
]
if bundle == "baeAppShortLibraryTests":
    # Two rows of cards: five and one in the landscape window, three and three
    # in the portrait one.
    albums = albums[:6]
if bundle == "baeAppLibraryChangeTests":
    # One album in three artists' groups, one after another, and a group after
    # them, so that a scroll goes past its three cards both ways.
    albums[20]["artists"] = ["Guest One", "Guest Three", "Guest Two"]
    for index in range(4):
        albums[index + 1]["artists"] = ["Singer"]
    # The oldest album, so the 40 above keep their places from the grid's
    # top. It is numbered 40 for its cover's colour.
    discs = [16, 14, 13, 14, 10, 9, 13, 13, 11, 10, 11, 13]
    albums.insert(
        0,
        {
            "title": "Album 40",
            "cover": cover(40),
            "artists": ["Artist"],
            "discs": [
                [f"Album 40 Track {disc}-{track:02d}" for track in range(1, count + 1)]
                for disc, count in enumerate(discs, start=1)
            ],
        },
    )
fixture = {"albums": albums, "watched_folders": [], "playlists": []}

if bundle == "baeAppPlayingTests":
    # (title, seconds, pregap seconds) of each track of the playing album.
    tracks = [
        (f"Deep Track {number:02d}", 1, 0) for number in range(1, 37)
    ] + [("Opening Track", 3, 0), ("Pregap Track", 10, 2)] + [
        (f"Deep Track {number:02d}", 1, 0) for number in range(39, 41)
    ]
    sheet = 'FILE "disc.wav" WAVE\n'
    seconds = 0

    def position(total):
        return f"{total // 60:02d}:{total % 60:02d}:00"

    for number, (title, length, pregap) in enumerate(tracks, start=1):
        sheet += f"  TRACK {number:02d} AUDIO\n    TITLE \"{title}\"\n"
        if pregap > 0:
            sheet += f"    INDEX 00 {position(seconds)}\n"
            seconds += pregap
        sheet += f"    INDEX 01 {position(seconds)}\n"
        seconds += length
    # Silent CD audio: 44.1 kHz, 16 bits, two channels.
    with wave.open(f"{root}/disc.wav", "wb") as disc:
        disc.setnchannels(2)
        disc.setsampwidth(2)
        disc.setframerate(44100)
        disc.writeframes(bytes(seconds * 44100 * 4))
    with open(f"{root}/disc.cue", "w") as file:
        file.write(sheet)
    fixture["playing"] = {
        "title": "Playing Album",
        "artists": ["Artist"],
        "cue_sheet": f"{root}/disc.cue",
        "track": 38,
        "position_ms": 7000,
    }
else:
    fixture["watched_folders"] = [
        {"path": f"{root}/music", "candidates": candidates}
    ]

with open(f"{root}/library.json", "w") as file:
    json.dump(fixture, file)
PYTHON
fi
if [[ "$ACTION" != build-for-testing ]]; then
    TESTS_STARTED=$SECONDS
    xcodebuild_tests "$BUNDLE_NAME" -resultBundlePath "$BUNDLE" \
        -test-timeouts-enabled YES -default-test-execution-time-allowance 60 \
        ${ONLY_TESTING[@]+"${ONLY_TESTING[@]}"} test-without-building || status=$?
fi

# A build that failed before testing leaves no bundle; its own status says so.
if [[ "$ACTION" != build-for-testing && -d "$BUNDLE" ]]; then
    token xcrun xcresulttool get test-results tests --path "$BUNDLE" > "$RESULTS/tests.json"
    python3 scripts/xcresult-tests-ran.py "$RESULTS/tests.json" --bundle "$BUNDLE_NAME" "$@" || status=1
fi

# A person who clicks or types on this Mac while its test windows are open
# changes what the tests see, and their tests fail for it. macOS counts the
# time since the last mouse or keyboard input (IOHIDSystem's HIDIdleTime, in
# nanoseconds); input sent to a window with `sendEvent` does not reset it, but
# baeUITests moves the real pointer, so its runs get no note.
if [[ "$ACTION" != build-for-testing && $status -ne 0 && "$BUNDLE_NAME" != baeUITests ]]; then
    idle_ns=$(ioreg -c IOHIDSystem | awk '/HIDIdleTime/ { print $NF; exit }')
    ran=$((SECONDS - TESTS_STARTED))
    if [[ -n "$idle_ns" ]] && ((idle_ns / 1000000000 < ran)); then
        echo "NOTE: someone used this Mac's mouse or keyboard $((idle_ns / 1000000000)) s ago, during the ${ran} s test run. That input can fail tests that open windows: rerun the failing tests with nobody at the Mac before you treat a failure as a bug." >&2
    fi
fi
exit "$status"
