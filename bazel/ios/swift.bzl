"""The Swift modules of the iPhone app, its tests and its shots, one for each
folder of Swift files, as Gazelle writes them (`builds-next bazel run
//:swift_gazelle`).

Gazelle's Swift plugin writes a swift_library for each folder of the app and
a swift_test for each folder of tests, from each file's imports; the
`map_kind` directives of apps/bae-ios/bae/BUILD.bazel make them these macros, which
give each module the iPhone app's compiler flags, build it only for iOS, and
declare the folder's files for bae's checks (check_srcs()), which every BUILD
file declares and Gazelle doesn't write.
"""

load("//bazel:check_srcs.bzl", "check_srcs")
load("//bazel/bridge:features.bzl", "platform_condition_copts")
load("//bazel:swift_debug.bzl", "SWIFT_DEBUG_COPTS")
load("//bazel:swift_library.bzl", "parallel_swift_library")

# The app's Swift flags: DEBUG outside optimized builds, and the conditions of
# the bridge's features.
IOS_SWIFT_COPTS = [
    "-swift-version",
    "6",
] + SWIFT_DEBUG_COPTS + platform_condition_copts("ios")

# The app's Swift builds only for iOS: an iOS rule's transition builds it for
# an iOS platform, and a build for the Mac skips it instead of compiling it
# against the Mac's SDK.
IOS_ONLY = ["@platforms//os:ios"]

def bae_ios_swift_library(name, srcs, module_name, deps = [], visibility = None, **kwargs):
    """A module of the iPhone app: the Swift files of one folder.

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
        copts = IOS_SWIFT_COPTS,
        # The index store, which the iPhone's screen-fields check reads
        # (bazel/macos/swift_outputs.bzl).
        features = ["swift.index_while_building"],
        module_name = module_name,
        target_compatible_with = IOS_ONLY,
        visibility = visibility,
        deps = deps,
        **kwargs
    )
    check_srcs()

def bae_ios_swift_test_library(name, srcs, module_name, deps = [], visibility = None, **kwargs):
    """A module of the iPhone app's tests or shots: the Swift files of one
    folder, which a test bundle or the shots host links
    (apps/bae-ios/bae/BUILD.bazel).

    Args:
        name: the target's name, the folder's.
        srcs: the folder's Swift files.
        module_name: the module's name.
        deps: the modules it imports.
        visibility: who may import it; the iPhone app's folder when none.
        **kwargs: swift_library's other attributes.
    """
    kwargs.pop("testonly", None)

    # Gazelle writes a folder whose files it reads as tests with no
    # visibility; every test module is for the bundles and shots of the
    # iPhone app's folder.
    if visibility == None:
        visibility = ["//apps/bae-ios/bae:__subpackages__"]
    parallel_swift_library(
        name = name,
        testonly = True,
        srcs = srcs,
        copts = IOS_SWIFT_COPTS,
        module_name = module_name,
        target_compatible_with = IOS_ONLY,
        visibility = visibility,
        deps = deps,
        **kwargs
    )
    check_srcs()
