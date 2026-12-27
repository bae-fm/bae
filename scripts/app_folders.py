"""The folders of the apps' Swift and Kotlin code that bae's source checks read.

A check takes from here the name of each folder it reads. A check's Bazel test
reads one package's files, and a folder's files are in many packages, so no such
test can tell that a folder has no source file. check-app-folders.py reads every
app's files and fails for each folder here that has none: a check that reads
such a folder, as one does after the code moves, passes without reading it.
"""

from __future__ import annotations

# Each folder named here, with the suffix of its source files.
SUFFIXES: dict[str, str] = {}


def _swift(folder: str) -> str:
    SUFFIXES[folder] = ".swift"
    return folder


def _kotlin(folder: str) -> str:
    SUFFIXES[folder] = ".kt"
    return folder


BAEKIT = _swift("apps/BaeKit/Sources/")
BAEKIT_UI_TEST_SUPPORT = _swift("apps/BaeKit/UITestSupport/")
MAC = _swift("apps/bae-macos/bae/Modules/")
MAC_TESTS = _swift("apps/bae-macos/bae/TestModules/")
IOS = _swift("apps/bae-ios/bae/Modules/")
IOS_TESTS = _swift("apps/bae-ios/bae/TestModules/")
# BaeKit's and each Apple app's whole folder, tests included.
BAEKIT_ROOT = _swift("apps/BaeKit/")
MAC_ROOT = _swift("apps/bae-macos/")
IOS_ROOT = _swift("apps/bae-ios/")

ANDROID = _kotlin("apps/bae-android/app/src/main/")
ANDROID_CODE = _kotlin(f"{ANDROID}java/fm/bae/app/")
ANDROID_FAST_VALUES = _kotlin("apps/bae-android/fastvalues/src/main/")
ANDROID_SCREEN_SUBSCRIPTION = _kotlin("apps/bae-android/screensubscription/src/main/")
