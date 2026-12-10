"""The Android NDK that bae-android/gradle.properties pins, as rules_android_ndk's
C toolchain for Android at the app's minSdk (bae-android/toolchain.sh)."""

load("@rules_android_ndk//:rules.bzl", "android_ndk_repository")

def _property(text, name):
    for line in text.splitlines():
        if line.startswith("bae.%s=" % name):
            return line.split("=", 1)[1].strip()
    fail("bae.%s is not set in bae-android/gradle.properties" % name)

def _android_ndk_impl(mctx):
    # bae-android is the Android lane's folder, not a package of this build.
    root = mctx.path(Label("//:MODULE.bazel")).dirname
    properties = mctx.read(root.get_child("bae-android").get_child("gradle.properties"))
    sdk = mctx.getenv("ANDROID_HOME") or mctx.getenv("ANDROID_SDK_ROOT") or (mctx.getenv("HOME") + "/Library/Android/sdk")
    android_ndk_repository(
        name = "androidndk",
        path = "%s/ndk/%s" % (sdk, _property(properties, "ndkVersion")),
        api_level = int(_property(properties, "minSdk")),
    )
    return mctx.extension_metadata(reproducible = True)

android_ndk = module_extension(
    implementation = _android_ndk_impl,
    environ = ["ANDROID_HOME", "ANDROID_SDK_ROOT", "HOME"],
)
