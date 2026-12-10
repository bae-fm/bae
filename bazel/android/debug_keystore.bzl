"""The debug keystore of the Mac that runs Bazel, which signs the debug APK.

AGP signs a debug build with ~/.android/debug.keystore, and a phone installs a
new build over the app only when the same key signs it. The Gradle actions run
with their own Android folder, so the APK action takes this Mac's keystore as
an input instead.
"""

def _debug_keystore_impl(rctx):
    keystore = rctx.path(rctx.getenv("HOME") + "/.android/debug.keystore")
    if not keystore.exists:
        fail("no debug keystore at %s: build the app once with Android Studio or Gradle to make one" % keystore)
    rctx.watch(keystore)
    rctx.symlink(keystore, "debug.keystore")
    rctx.file("BUILD.bazel", """exports_files(["debug.keystore"])\n""")

debug_keystore = repository_rule(implementation = _debug_keystore_impl)
