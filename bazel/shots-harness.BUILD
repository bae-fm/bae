# The shots harness's sources, which `builds shots harness <platform>` copies
# into a checkout for its tests and shots host to compile: each platform's
# folders, as the targets that compile them name them.

package(default_visibility = ["//visibility:public"])

exports_files(glob(["**/*.swift"]))

filegroup(
    name = "android",
    srcs = glob(["android/*.kt"]),
)

filegroup(
    name = "mac",
    srcs = glob(["mac/*.swift"]),
)

filegroup(
    name = "ios_host",
    srcs = glob(["ios/host/*.swift"]),
)

filegroup(
    name = "ios_shared",
    srcs = glob(["ios/shared/*.swift"]),
)

filegroup(
    name = "ios_tests",
    srcs = glob(["ios/tests/*.swift"]),
)
