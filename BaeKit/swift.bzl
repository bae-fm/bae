"""The Swift modules of BaeKit, the code the Mac and iPhone apps share, one for
each folder of BaeKit/Sources, as Gazelle writes them (`builds bazel run
//:swift_gazelle`).

The `map_kind` directive of BaeKit/BUILD.bazel makes Gazelle's swift_library
this macro, which gives each module bae's compiler flags and declares the
folder's files for bae's checks (check_srcs()), which every BUILD file declares
and Gazelle doesn't write. BaeKit builds for macOS and iOS, so its flags name
no platform's bridge features.
"""

load("//bazel:swift_debug.bzl", "SWIFT_DEBUG_COPTS")
load("@rules_swift//swift:swift.bzl", "swift_library")
load("//bazel:check_srcs.bzl", "check_srcs")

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
    swift_library(
        name = name,
        srcs = srcs,
        copts = [
            "-swift-version",
            "6",
        ] + SWIFT_DEBUG_COPTS,
        module_name = module_name,
        visibility = visibility,
        deps = deps,
        **kwargs
    )
    check_srcs()
