#!/bin/sh
# Xcode's swift-format, as the commit hook ran it before Bazel.
exec xcrun swift-format "$@"
