"""rust_test as the crates' BUILD files call it (build_gen_config.py's
RUST_TEST_LOAD). A target that SHARDS names runs in that many shards, each a
one-core action that runs its part of the tests. libtest has no sharding of its
own, so such a target runs its binary through rust_test_shard.sh. The binary is
the target <name>_binary, which builds and lints with the rest and which
`bazel test` leaves out (.bazelrc)."""

load("@rules_rust//rust:defs.bzl", _rust_test = "rust_test")
load("@rules_shell//shell:sh_test.bzl", "sh_test")

# The test targets whose whole run takes longer than their time limit on one
# core.
SHARDS = {"bae-app-base:test_integration": 16}

def rust_test(name, **kwargs):
    shards = SHARDS.get("%s:%s" % (native.package_name(), name))
    if not shards:
        _rust_test(name = name, **kwargs)
        return

    binary = name + "_binary"
    _rust_test(name = binary, tags = kwargs.get("tags", []) + ["shard-binary"], **{
        key: value
        for key, value in kwargs.items()
        if key != "tags"
    })
    sh_test(
        name = name,
        srcs = ["//bazel:rust_test_shard.sh"],
        args = ["$(rootpath :%s)" % binary],
        data = kwargs.get("data", []) + [":" + binary],
        # What rust_test sets for a test it runs itself: the crate's folder,
        # which tests read their fixtures from.
        env = dict(kwargs.get("env", {}), CARGO_MANIFEST_DIR = native.package_name()),
        exec_properties = kwargs.get("exec_properties", {}),
        shard_count = shards,
        size = kwargs.get("size"),
        tags = kwargs.get("tags"),
        target_compatible_with = kwargs.get("target_compatible_with"),
    )
