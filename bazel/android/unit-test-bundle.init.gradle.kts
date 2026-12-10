// Bazel's unit-test bundles (bazel/android/gradle.bzl): for each module, a task
// bazelUnitTestBundle that builds everything the module's testFullDebugUnitTest
// reads, runs no test, and copies into <bazel.unitTestBundles>/<module> the
// test JVM's classpath, its Robolectric runtimes and configuration, and
// java.args, the arguments that start that JVM as Gradle starts it. Bazel runs
// each test class from the bundle (bazel/android/unit_test.bzl), in the
// module's folder, where a path in java.args starts with
// <bazel.bundleFromModule>/<module>.

val bundles = File(gradle.startParameter.projectProperties.getValue("bazel.unitTestBundles"))
val bundleFromModule = gradle.startParameter.projectProperties.getValue("bazel.bundleFromModule")

// Writes [properties] as java.util.Properties reads them, sorted and with no date, so
// that a bundle's bytes depend only on what it holds.
fun writeProperties(
    file: File,
    properties: Map<String, String>,
) {
    fun escape(text: String) =
        text
            .replace("\\", "\\\\")
            .replace(":", "\\:")
            .replace("=", "\\=")
            .replace(" ", "\\ ")
    file.writeText(properties.toSortedMap().entries.joinToString("") { (key, value) -> "${escape(key)}=${escape(value)}\n" })
}

fun readProperties(file: File): Map<String, String> {
    val properties = java.util.Properties().apply { file.reader().use(::load) }
    return properties.stringPropertyNames().associateWith(properties::getProperty)
}

gradle.projectsEvaluated {
    allprojects {
        val test = tasks.findByName("testFullDebugUnitTest") as Test? ?: return@allprojects
        val module = name
        val userHome = gradle.gradleUserHomeDir
        val checkout = rootDir.parentFile
        tasks.register("bazelUnitTestBundle") {
            dependsOn(test.taskDependencies)
            doLast {
                val bundle = File(bundles, module)
                bundle.deleteRecursively()
                bundle.mkdirs()

                fun fromModule(path: String) = "$bundleFromModule/$module/$path"

                // Copies [file] into the bundle at [path] and returns the path the test JVM opens it by.
                fun carry(
                    file: File,
                    path: String,
                ): String {
                    file.copyRecursively(File(bundle, path))
                    return fromModule(path)
                }

                val classpath =
                    test.classpath.files
                        .filter { it.exists() }
                        .mapIndexed { index, entry -> carry(entry, "classpath/%03d-%s".format(index, entry.name)) }

                // AGP's Robolectric configuration names the merged manifest, resources and
                // assets by their paths in this build, from the module's folder.
                File(bundle, "classpath")
                    .walkTopDown()
                    .filter { it.isFile && it.path.endsWith("com/android/tools/test_config.properties") }
                    .forEach { config ->
                        writeProperties(
                            config,
                            readProperties(config).mapValues { (key, value) ->
                                val file = projectDir.resolve(value)
                                if (file.exists()) carry(file, "robolectric-config/$key-${file.name}") else value
                            },
                        )
                    }

                val arguments =
                    test.allJvmArgs.mapNotNull { argument ->
                        when {
                            // Robolectric's Android runtimes, as the root build script resolves them.
                            // Robolectric opens each from the folder of the file that names it.
                            argument.startsWith("-Drobolectric-deps.properties=") -> {
                                writeProperties(
                                    File(bundle, "robolectric-deps.properties"),
                                    readProperties(File(argument.substringAfter("="))).mapValues { (_, path) ->
                                        val jar = File(path)
                                        carry(jar, "robolectric/${jar.name}")
                                        "robolectric/${jar.name}"
                                    },
                                )
                                "-Drobolectric-deps.properties=${fromModule("robolectric-deps.properties")}"
                            }

                            // The host bridge's folder, which the Bazel test names from its own inputs.
                            argument.startsWith("-Djna.library.path=") -> {
                                null
                            }

                            else -> {
                                argument
                            }
                        }
                    }
                arguments.forEach { argument ->
                    check(!argument.contains(checkout.path) && !argument.contains(userHome.path)) {
                        "bazelUnitTestBundle: the test JVM argument $argument names a file of this build; carry it into the bundle"
                    }
                }
                // A java @-file: one argument a line, each quoted.
                File(bundle, "java.args").writeText(
                    (arguments + listOf("-cp", classpath.joinToString(":")))
                        .joinToString("\n") { "\"" + it.replace("\\", "\\\\").replace("\"", "\\\"") + "\"" } + "\n",
                )
            }
        }
    }
}
