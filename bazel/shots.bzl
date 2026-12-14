"""The shots test targets, which `builds shots take` runs: each is tagged
`shots-<platform>`, and asks for a worker that draws in the environment the
run names (bazel/shots_environment.bzl), so that a branch's pictures and its
merge base's are drawn in one environment."""

load("@shots_environment//:properties.bzl", "SHOTS_PROPERTIES")

def shots_tags(platform):
    """The tags of the shots test target of `platform`.

    The target is `manual`: only a shots run, which names it, runs it.
    """
    return ["shots-" + platform, "manual"]

def shots_properties(properties):
    """`properties`, with what the test action asks for a shots run's environment."""
    return properties | {
        "test." + name: value
        for name, value in SHOTS_PROPERTIES.items()
    }
