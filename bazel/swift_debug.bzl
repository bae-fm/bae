"""Swift's DEBUG condition enables development code and helpers that call the bridge's test exports.

Optimized dev builds and Mac release configurations omit those exports.
Checks can select the Mac release features with unoptimized compiler settings.
In that configuration, both bae and rules_swift must omit -DDEBUG.
"""

SWIFT_DEBUG_COPTS = select({
    "//bazel:optimized": [],
    "//bazel/macos:release": [],
    "//conditions:default": ["-DDEBUG"],
})

SWIFT_RELEASE_FEATURES = select({
    "//bazel/macos:release": ["-swift.dbg", "-swift.fastbuild"],
    "//conditions:default": [],
})
