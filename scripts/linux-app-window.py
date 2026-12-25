#!/usr/bin/env python3
"""Read the windows on a Linux display through its accessibility bus, as a screen
reader does, or press one of their controls. The scripts that open the Linux app
use it (linux-app-session.sh), and the app's windows are the only ones there.

Usage:
  linux-app-window.py words         Print the name and the description of each
                                    part that shows, one to a line.
  linux-app-window.py press NAME    Press the control of that name. Fails unless
                                    exactly one shows.
"""

import sys

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib  # noqa: E402


def children(node):
    for index in range(node.get_child_count()):
        # None for a part that left the window since the count was read.
        if (child := node.get_child_at_index(index)) is not None:
            yield child


def shown_parts(node):
    """The parts under the node that show, in reading order."""
    for child in children(node):
        if child.get_state_set().contains(Atspi.StateType.SHOWING):
            yield child
        yield from shown_parts(child)


def main(arguments):
    parts = shown_parts(Atspi.get_desktop(0))
    match arguments:
        case ["words"]:
            for part in parts:
                for words in (part.get_name(), part.get_description()):
                    if words:
                        print(words)
        case ["press", name]:
            controls = [part for part in parts if part.get_name() == name and part.is_action()]
            if len(controls) != 1:
                sys.exit(f"{len(controls)} controls named {name} show")
            if not Atspi.Action.do_action(controls[0], 0):
                sys.exit(f"The app refused a press of {name}")
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except GLib.Error as error:
        sys.exit(f"The accessibility bus failed: {error.message}")
