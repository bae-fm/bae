"""A module's unit tests: one compile and Robolectric runner, one Bazel test per file.

One kt_android_local_test compiles the module's test sources, merges the
manifests and resources the tests read for Robolectric, and assembles the
test classpath. Each test file is an android_class_test over it
(robolectric.bzl), named as the file, so NativeLink caches and runs each file
on its own. A test that runs several classes, such as a file that declares
more than one or the shots test, runs a JUnit suite of them that the runner
compiles with the tests. One action lists each test's cases from the module's
test sources, which the test returns in its output group `test_cases`
(//bazel/test_cases:test_cases.bzl).
"""

load("@rules_kotlin//kotlin:android.bzl", "kt_android_local_test")
load("//bazel:test_kind.bzl", "kind_tag")
load("//bazel/test_cases:test_cases.bzl", "kotlin_test_case_lists")
load(":robolectric.bzl", "android_class_test")

_SUITE_PACKAGE = "bazel.suites"

def _junit_suite_impl(ctx):
    source = ctx.actions.declare_file("%s/%s.java" % (ctx.label.name, ctx.attr.class_name))
    ctx.actions.write(source, """package {package};

@org.junit.runner.RunWith(org.junit.runners.Suite.class)
@org.junit.runners.Suite.SuiteClasses({{
{classes}
}})
public final class {name} {{}}
""".format(
        package = _SUITE_PACKAGE,
        classes = ",\n".join(["    %s.class" % c for c in ctx.attr.classes]),
        name = ctx.attr.class_name,
    ))
    return [DefaultInfo(files = depset([source]))]

_junit_suite = rule(
    implementation = _junit_suite_impl,
    attrs = {
        "class_name": attr.string(mandatory = True),
        "classes": attr.string_list(mandatory = True),
    },
)

def android_unit_tests(
        name,
        srcs,
        deps,
        test_classes,
        custom_package,
        module = None,
        resources = [],
        plugins = [],
        manifest_values = {},
        class_attrs = {},
        suites = {}):
    """Declares a module's test runner and one test per test file.

    Args:
      name: The runner's name.
      srcs: The module's test sources.
      module: The module's library, whose internal declarations the tests
        see, as Gradle compiles a module's unit tests. A module of several
        libraries, such as the app, has none, and its tests see only what
        the libraries make public.
      deps: The test libraries the tests compile against.
      test_classes: (name, path, qualified names joined with spaces, kind) of
        each test file (test_classes.bzl). Its target takes the kind's tag.
      custom_package: The Java package of the tests' R class.
      resources: Java resources the tests read from their classpath.
      plugins: Compiler plugins, such as Compose's.
      manifest_values: The placeholders and minSdkVersion of the module's
        manifests, which the tests' merged manifest needs.
      class_attrs: For a test file's name, the android_class_test attributes
        (jvm_flags, data, native_libs) that it alone needs.
      suites: More tests, each a name: the android_class_test attributes,
        with `classes`, the qualified names of the classes it runs.
    """
    tests = {}
    for test, _path, qualified_names, kind in test_classes:
        tests[test] = dict(
            class_attrs.get(test, {}),
            classes = qualified_names.split(" "),
            tags = [kind_tag(kind)],
        )
    for test, attrs in suites.items():
        if test in tests:
            fail("%s is both a test file and a suite" % test)
        tests[test] = attrs

    suite_sources = []
    for test, attrs in tests.items():
        if len(attrs["classes"]) > 1:
            class_name = test[0].upper() + test[1:] + "Suite"
            _junit_suite(
                name = "%s_suite_%s" % (name, test),
                class_name = class_name,
                classes = attrs["classes"],
                testonly = True,
            )
            suite_sources.append(":%s_suite_%s" % (name, test))
            attrs["test_class"] = "%s.%s" % (_SUITE_PACKAGE, class_name)
        else:
            attrs["test_class"] = attrs["classes"][0]

    kt_android_local_test(
        name = name,
        srcs = srcs + suite_sources,
        associates = [module] if module else [],
        custom_package = custom_package,
        data = ["//bazel/android:robolectric_runtimes"],
        manifest_values = manifest_values,
        plugins = plugins,
        resources = resources,
        robolectric_properties_file = "//bazel/android:robolectric_runtimes",
        # The runner runs no class of its own: each android_class_test names
        # the class it runs.
        tags = ["manual"],
        test_class = tests[test_classes[0][0]]["test_class"],
        deps = deps,
    )
    test_cases = kotlin_test_case_lists(
        name = name + "_test_cases",
        srcs = srcs,
        lists = {test: attrs["classes"] for test, attrs in tests.items()},
    )
    for test, attrs in tests.items():
        attrs = dict(attrs)
        attrs.pop("classes")
        android_class_test(
            name = test,
            runner = name,
            test_cases = [test_cases[test]],
            **(dict(size = "medium") | attrs)
        )
