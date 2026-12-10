"""The Android unit test classes, found in the modules' test sources.

A test class is a Kotlin file of a module's test source sets (src/test and
the full edition's src/testFull) that holds JUnit's @Test, named as its file
is, as bae-android/test-class.sh finds a class. The repository's classes.bzl
lists each module's classes, as (name, path in the module, qualified
name), and BUILD files make one test target of each.
"""

_MODULES = ["app", "fastvalues", "screensubscription"]
_SOURCE_SETS = ["src/test", "src/testFull"]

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

def _android_test_classes_impl(rctx):
    android = rctx.path(Label("//bae-android:settings.gradle.kts")).dirname
    classes = {}
    modules = {}
    for module in _MODULES:
        found = []
        for source_set in _SOURCE_SETS:
            folder = android.get_child(module).get_child(source_set)
            if not folder.exists:
                continue
            rctx.watch_tree(folder)
            for file in _kotlin_files(folder):
                text = rctx.read(file, watch = "no")
                if "@Test" not in text or "org.junit.Test" not in text:
                    continue
                name = file.basename[:-len(".kt")]
                path = str(file)[len(str(android.get_child(module))) + 1:]
                if name in classes:
                    fail("%s.kt is a test class of both %s and %s" % (name, classes[name], module))
                classes[name] = module
                package = [line[len("package "):].strip() for line in text.split("\n") if line.startswith("package ")]
                found.append((name, path, ".".join(package + [name])))
        modules[module] = sorted(found)
    rctx.file("classes.bzl", "ANDROID_TEST_CLASSES = %s\n" % repr(modules))
    rctx.file("BUILD.bazel", "exports_files([\"classes.bzl\"])\n")

android_test_classes = repository_rule(
    implementation = _android_test_classes_impl,
)
