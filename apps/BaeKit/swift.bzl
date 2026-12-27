"""The Swift modules of BaeKit, the code the Mac and iPhone apps share, one for
each folder of apps/BaeKit/Sources, as Gazelle writes them
(`builds-next bazel run //:swift_gazelle`).

The `map_kind` directive of apps/BaeKit/BUILD.bazel makes Gazelle's swift_library
this macro, which gives each module bae's compiler flags and declares the
folder's files for bae's checks (check_srcs()), which every BUILD file declares
and Gazelle doesn't write. BaeKit builds for macOS and iOS, so its flags name
no platform's bridge features.
"""

load("//bazel:swift_debug.bzl", "SWIFT_DEBUG_COPTS", "SWIFT_RELEASE_FEATURES")
load("//bazel:swift_library.bzl", "parallel_swift_library")
load("//bazel:check_srcs.bzl", "check_srcs")

# BaeKit builds only for Apple's platforms: a build for another, such as a
# check under --config=box, which builds for Linux, leaves its modules out.
APPLE_ONLY = select({
    "@platforms//os:macos": [],
    "@platforms//os:ios": [],
    "//conditions:default": ["@platforms//:incompatible"],
})

# What the apps' checks read from each module's compile
# (bazel/macos/swift_outputs.bzl): the index store, which checks of both apps
# read, and the strings the compile finds, which the Mac's localizable-strings
# check reads.
CHECKED_SWIFT_FEATURES = select({
    "@platforms//os:macos": [
        "swift.index_while_building",
        "swift.emit_localized_strings",
    ],
    "@platforms//os:ios": ["swift.index_while_building"],
    "//conditions:default": [],
})

def baekit_swift_library(name, srcs, module_name, deps = [], visibility = None, **kwargs):
    """A module of BaeKit: the Swift files of one folder.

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
        copts = [
            "-swift-version",
            "6",
        ] + SWIFT_DEBUG_COPTS,
        features = CHECKED_SWIFT_FEATURES + SWIFT_RELEASE_FEATURES,
        module_name = module_name,
        target_compatible_with = APPLE_ONLY,
        visibility = visibility,
        deps = deps,
        **kwargs
    )
    check_srcs()
