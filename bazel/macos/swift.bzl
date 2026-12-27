"""The Swift modules of the Mac app and its tests, one for each folder of
Swift files, as Gazelle writes them (`builds-next bazel run //:swift_gazelle`).

Gazelle's Swift plugin writes a swift_library for each folder of the app and
a swift_test for each folder of tests, from each file's imports; the
`map_kind` directives of apps/bae-macos/bae/BUILD.bazel make them these macros,
which give each module bae's compiler flags and declare the folder's files
for bae's checks (check_srcs()), which every BUILD file declares and Gazelle
doesn't write.
"""

load("//bazel:check_srcs.bzl", "check_srcs")
load("//bazel/bridge:features.bzl", "platform_condition_copts")
load("//bazel:swift_debug.bzl", "SWIFT_DEBUG_COPTS", "SWIFT_RELEASE_FEATURES")
load("//bazel:swift_library.bzl", "parallel_swift_library")

# The app's Swift flags follow the bridge's features and test exports.
SWIFT_COPTS = [
    "-swift-version",
    "6",
] + SWIFT_DEBUG_COPTS + platform_condition_copts("macos")

# The Mac app's Swift builds only for macOS: a build for another platform, such
# as a test build under --config=box, which builds for Linux, skips it instead
# of compiling it with the Mac's toolchain on the box.
MACOS_ONLY = ["@platforms//os:macos"]

# What the checks of the app's Swift read from each module's compile: the index
# store, which the screen-fields, Periphery and environment checks read, and the
# strings the compile finds, which the localizable-strings check reads
# (bazel/macos/swift_outputs.bzl).
CHECKED_SWIFT_FEATURES = [
    "swift.index_while_building",
    "swift.emit_localized_strings",
]

def bae_swift_library(name, srcs, module_name, deps = [], visibility = None, **kwargs):
    """A module of the Mac app: the Swift files of one folder.

    Args:
        name: the target's name, the folder's.
        srcs: the folder's Swift files.
        module_name: the module's name.
        deps: the modules it imports.
        visibility: who may import it.
        **kwargs: swift_library's other attributes.
    """
    parallel_swift_library(
        name = name,
        srcs = srcs,
        copts = SWIFT_COPTS,
        features = CHECKED_SWIFT_FEATURES + SWIFT_RELEASE_FEATURES,
        module_name = module_name,
        target_compatible_with = MACOS_ONLY,
        visibility = visibility,
        deps = deps,
        **kwargs
    )
    check_srcs()

def bae_swift_test_library(name, srcs, module_name, deps = [], visibility = None, **kwargs):
    """A module of the Mac tests or shots: the Swift files of one folder,
    which a test bundle links (bazel/macos/tests.bzl).

    Args:
        name: the target's name, the folder's.
        srcs: the folder's Swift files.
        module_name: the module's name, which must be `name`: a bundle's test
            filter names modules by their targets (bazel/macos/tests.bzl).
        deps: the modules it imports.
        visibility: who may import it; the Mac app's folder when none.
        **kwargs: swift_library's other attributes.
    """
    kwargs.pop("testonly", None)
    if module_name != name:
        fail("%s: module_name must be the target's name, not %s" % (name, module_name))

    # Gazelle writes a folder whose files it reads as tests with no
    # visibility; every test module is for the bundles and shots of the Mac
    # app's folder.
    if visibility == None:
        visibility = ["//apps/bae-macos/bae:__subpackages__"]
    parallel_swift_library(
        name = name,
        testonly = True,
        srcs = srcs,
        copts = SWIFT_COPTS,
        features = ["swift.index_while_building"],
        module_name = module_name,
        target_compatible_with = MACOS_ONLY,
        visibility = visibility,
        deps = deps,
        **kwargs
    )
    check_srcs()
