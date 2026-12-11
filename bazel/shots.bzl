"""The shots test targets, which `builds shots take` runs: each is tagged
`shots-<platform>`, and runs on the worker of the host that
`--//bazel:shots_host` names, so that a branch's pictures and its merge
base's are drawn on one Mac."""

# builds' names of the hosts (`builds host list`).
SHOTS_HOSTS = [
    "local",
    "m1",
]

def shots_tags(platform):
    """The tags of the shots test target of `platform`.

    The target is `manual`: only a shots run, which names it, runs it.
    """
    return ["shots-" + platform, "manual"]

def shots_properties(properties):
    """`properties`, with the test action's host when a shots run names one."""
    return select({
        "//bazel:shots_on_" + host: properties | {"test.host": host}
        for host in SHOTS_HOSTS
    } | {"//conditions:default": properties})
