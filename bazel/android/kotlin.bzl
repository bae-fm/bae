"""The Kotlin library of one source folder of the Android app.

Gazelle writes one of these for each folder of Kotlin sources under
bae-android, with the folder's imports as its deps (apps/bae-android/BUILD.bazel).
Aspect's Kotlin extension resolves deps only for rules named
`kt_jvm_library`, so the folders' BUILD files load this macro under that
name. It compiles the folder as rules_kotlin's kt_android_library, which
passes the resources and manifests of the AARs it uses on to the APK, with
Compose's compiler plugin when the folder imports Compose's runtime. It also
declares the folder's files for bae's checks (check_srcs()), which every
BUILD file declares and Gazelle doesn't write.
"""

load("@rules_kotlin//kotlin:android.bzl", "kt_android_library")
load("//bazel:check_srcs.bzl", "check_srcs")

_COMPOSE_RUNTIME = Label("@maven//:androidx_compose_runtime_runtime_android")

def kt_jvm_library(name, srcs, deps = [], **kwargs):
    """A folder's Kotlin library.

    Args:
      name: The folder's name.
      srcs: The folder's Kotlin files.
      deps: The libraries its imports name.
      **kwargs: kt_android_library's other attributes.
    """
    plugins = []
    if _COMPOSE_RUNTIME in [native.package_relative_label(dep) for dep in deps]:
        plugins.append(Label("//bazel/android:compose_compiler_plugin"))
    kt_android_library(
        name = name,
        srcs = srcs,
        deps = deps,
        plugins = plugins,
        visibility = ["//apps/bae-android:__subpackages__"],
        **kwargs
    )
    check_srcs()
