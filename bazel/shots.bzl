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

def compared_shots_tags(platform):
    """The tags of the test that draws `platform`'s shots and compares them with
    their boards (@shots//shots:shots_test.bzl).

    The target is `manual`: only a run that selects scenes runs it.
    """
    return ["shots-compared-" + platform, "manual"]

def shots_env_inherit(platform):
    """The variables that the shots test of `platform` takes from the client.

    `builds shots take` and CI's runs set them per platform, so one Bazel
    command can run the shots tests of every app, and a change to one app's
    selection reruns only that app's shots test (`env_inherit` is part of
    each test's own key, as `--test_env` is part of every test's).
    """
    names = ["SELECT", "BOARD_SIZES", "ENVIRONMENT"] + (["WINDOWS"] if platform == "mac" else [])
    return ["BUILDS_SHOTS_%s_%s" % (name, platform.upper()) for name in names]

def shots_room(platform, properties):
    """`properties`, with what a test that draws `platform`'s shots takes of its
    worker: for a Mac, one `mac_shots`."""

    # Mac shots runs that run at once on one Mac slow each other, so each Mac
    # offers a count of them.
    if platform == "mac":
        return properties | {"test.mac_shots": "1"}
    return properties

def shots_properties(platform, properties):
    """`properties`, with what the test action of `platform`'s shots asks for:
    its room (shots_room) and the shots run's environment."""
    asked = SHOTS_PROPERTIES[platform]
    return shots_room(platform, properties) | {"test." + name: value for name, value in asked.items()}
