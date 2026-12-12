"""Swift's DEBUG condition, which follows Rust's debug assertions.

The bridge exports its test-only calls under `cfg(debug_assertions)`, which
rules_rust turns on in every compilation mode but opt, so the Swift code that
calls them compiles under `#if DEBUG` in the same modes, as Xcode's Debug and
Release configurations set it.
"""

SWIFT_DEBUG_COPTS = select({
    "//bazel:optimized": [],
    "//conditions:default": ["-DDEBUG"],
})
