"""The kind of each app test target, which its `kind:<name>` tag states.

CI's report counts test results by this tag. The tag selects no test.
"""

_KINDS = [
    # Runs in the app, mostly against a fake core, and checks behavior and work
    # counts.
    "interaction",
    # Runs the app against the real core and a sample library.
    "smoke",
    # Launches the app as a process of its own.
    "xcuitest",
    # Tests code without driving a screen of the app.
    "unit",
    # The code that takes the shots, and its tests.
    "shots-harness",
]

def kind_tag(kind):
    """The tag of a test target of `kind`, which fails on a kind not listed."""
    if kind not in _KINDS:
        fail("%s is no test kind: give one of %s" % (kind, ", ".join(_KINDS)))
    return "kind:" + kind
