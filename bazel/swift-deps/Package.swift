// swift-tools-version: 6.0
// The Swift packages that the Bazel build of the Mac app resolves, at the
// versions apps/bae-macos/bae/project.yml and apps/BaeKit/Package.swift name.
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
