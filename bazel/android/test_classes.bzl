"""The Android unit test classes, found in the modules' test sources.

A test file is a Kotlin file of a module's test source sets (src/test and
the full edition's src/testFull) that holds JUnit's @Test. The repository's
classes.bzl lists each module's test files other than its capture files, as
(the file's name, its path in the module, the qualified names of its classes
that declare a test, joined with spaces, its kind), and each module's BUILD
file makes one test target of each, named as the file is (unit_test.bzl).

A capture file is a file of a `shots` package whose tests draw boards with
the shots harness's `shot` or `component`. Its tests skip unless a shots run
asks for their boards, so it gets no test target of its own: the repository's
ANDROID_SHOT_CLASSES lists each module's capture classes, which the module's
shots test runs, and the shots row of CI's report judges their scenes. A
component's capture file is named as the component and declares its class
under another name.

The rule reads each other file's kind (//bazel:test_kind.bzl) from its source:
a file of a `shots` package, which tests the shots harness, is
`shots-harness`, and otherwise the applications that its
`application = <Class>::class` annotations name decide. A class that descends
from _SMOKE_APP makes it `smoke`, one that descends from _FAKE_APP makes it
`interaction`, and a file that names neither is `unit`.
"""

_MODULES = ["app", "fastvalues", "screensubscription"]
_SOURCE_SETS = ["src/test", "src/testFull"]

# What may precede `class` on the line that declares a top-level class.
_CLASS_MODIFIERS = ["internal", "private", "public", "abstract", "open"]

# The application that runs the app over a fake core, and the one that runs it
# on the real core.
_FAKE_APP = "FakeCoreTestApp"
_SMOKE_APP = "CoreSmokeTestApp"

# Android's own application, which runs none of bae.
_PLAIN_APP = "Application"

def _kotlin_files(folder):
    found = []
    pending = [folder]
    for _ in range(100000):
        if not pending:
            break
        current = pending.pop()
        for entry in current.readdir():
            if entry.is_dir:
                pending.append(entry)
            elif entry.basename.endswith(".kt"):
                found.append(entry)
    return found

def _class_name(line):
    """The name of the top-level class that `line` declares, or None."""
    words = line.split("(")[0].replace(":", " ").split(" ")
    if "class" in words and all([word in _CLASS_MODIFIERS for word in words[:words.index("class")]]):
        return words[words.index("class") + 1]
    return None

def _declared_superclasses(text):
    """Each top-level class of `text` that extends a class, with that class."""
    found = {}
    for line in text.split("\n"):
        name = _class_name(line)
        if name and " : " in line:
            found[name] = line.split(" : ")[1].split("(")[0].split(" ")[0]
    return found

def _descends(name, base, superclasses):
    for _ in range(len(superclasses) + 1):
        if name == base:
            return True
        name = superclasses.get(name)
    return False

# The functions of the shots harness's BoardShot that draw a board.
_DRAWING_FUNCTIONS = ["shot", "component"]

def _draws_boards(text):
    """Whether the Kotlin source `text` calls a function that draws a board."""
    for name in _DRAWING_FUNCTIONS:
        pieces = text.split(name + "(")
        for before in pieces[:-1]:
            if not before or not (before[-1].isalnum() or before[-1] in "_."):
                return True
    return False

def _test_kind(path, package, text, superclasses):
    """The kind of the test file at `path`, of `package`, with source `text`."""
    if "shots" in package.split("."):
        return "shots-harness"
    kinds = []
    for after in text.split("application = ")[1:]:
        app = after.split("::class")[0]
        if not app.isalnum():
            continue
        if _descends(app, _SMOKE_APP, superclasses):
            kinds.append("smoke")
        elif _descends(app, _FAKE_APP, superclasses):
            kinds.append("interaction")
        elif app != _PLAIN_APP:
            fail("%s runs %s, which descends from neither %s nor %s: say in test_classes.bzl what kind it makes a test" % (path, app, _FAKE_APP, _SMOKE_APP))
    for kind in ["smoke", "interaction"]:
        if kind in kinds:
            return kind
    return "unit"

def _declared_test_classes(text):
    """The top-level classes of the Kotlin source `text` that declare a test."""
    found = []
    current = None
    for line in text.split("\n"):
        name = _class_name(line)
        if name:
            current = name
        elif line.strip().startswith("@Test") and current and current not in found:
            found.append(current)
    return found

def _android_test_classes_impl(rctx):
    android = rctx.path(Label("//apps/bae-android:BUILD.bazel")).dirname
    classes = {}
    modules = {}
    shots = {}
    for module in _MODULES:
        found = []
        tests = []
        captures = []
        superclasses = {}
        for source_set in _SOURCE_SETS:
            folder = android.get_child(module).get_child(source_set)
            if not folder.exists:
                continue
            rctx.watch_tree(folder)
            for file in _kotlin_files(folder):
                text = rctx.read(file, watch = "no")
                superclasses.update(_declared_superclasses(text))
                if "@Test" not in text or "org.junit.Test" not in text:
                    continue
                name = file.basename[:-len(".kt")]
                path = str(file)[len(str(android.get_child(module))) + 1:]
                if name in classes:
                    fail("%s.kt is a test class of both %s and %s" % (name, classes[name], module))
                classes[name] = module
                package = [line[len("package "):].strip() for line in text.split("\n") if line.startswith("package ")]
                declared = _declared_test_classes(text)
                if not declared:
                    fail("%s declares no class with a test" % file)
                if "shots" in "".join(package).split(".") and _draws_boards(text):
                    captures.extend([".".join(package + [one]) for one in declared])
                    continue
                tests.append((name, path, package, declared, text))

        # A file's kind follows its application's superclasses, which other
        # files declare, so it waits for every file of the module.
        for name, path, package, declared, text in tests:
            qualified_names = " ".join([".".join(package + [one]) for one in declared])
            found.append((name, path, qualified_names, _test_kind(path, "".join(package), text, superclasses)))
        modules[module] = sorted(found)
        shots[module] = sorted(captures)
    rctx.file("classes.bzl", "ANDROID_TEST_CLASSES = %s\nANDROID_SHOT_CLASSES = %s\n" % (repr(modules), repr(shots)))
    rctx.file("BUILD.bazel", "exports_files([\"classes.bzl\"])\n")

android_test_classes = repository_rule(
    implementation = _android_test_classes_impl,
)
