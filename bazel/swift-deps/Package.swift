// swift-tools-version: 6.0
// The Swift packages that the Bazel build of the Mac app resolves.
import PackageDescription

let package = Package(
  name: "bae-bazel-swift-deps",
  platforms: [.macOS(.v15)],
  dependencies: [
    .package(url: "https://github.com/sparkle-project/Sparkle", exact: "2.9.0"),
    .package(url: "https://github.com/apple/swift-collections", from: "1.4.1"),
    .package(url: "https://github.com/getsentry/sentry-cocoa", exact: "9.18.0"),
  ]
)
