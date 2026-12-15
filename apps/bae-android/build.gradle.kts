plugins {
    id("com.android.application") version "8.7.3" apply false
    id("com.android.library") version "8.7.3" apply false
    id("org.jetbrains.kotlin.android") version "2.0.21" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.0.21" apply false
}

// A JVM unit test that hangs fails the run within testTimeoutSeconds and names itself.
// The limit sits above the tests' HANG_GUARD (45 s), so a test stuck on a bounded wait
// fails with that wait's message; this is for hangs nothing bounds. A test that
// legitimately needs longer than the limit cannot say so: split it.
// Gradle's Test task times out only as a whole, and JUnit 4 has no global per-test
// timeout, so the build watches each test from outside: once one has run past the
// limit, the watchdog logs its name, asks the test JVM for a thread dump, and kills
// the JVM, which Gradle reports as a failed test run.
val testTimeoutSeconds = 60L

// Robolectric's Android runtime for each SDK a test runs on: 32 and 34 for the tests that
// name them in @Config, and 35, the targetSdk, for every other test. Gradle resolves them as
// dependencies, which its cache keeps, and Robolectric reads each from the cache through the
// robolectric-deps.properties file that names its jar, so a test run never fetches a runtime
// from Maven itself. A test on an SDK not listed here fails, naming the runtime it lacks.
val robolectricRuntimes =
    listOf(
        "org.robolectric:android-all-instrumented:12.1-robolectric-8229987-i7",
        "org.robolectric:android-all-instrumented:14-robolectric-10818077-i7",
        "org.robolectric:android-all-instrumented:15-robolectric-12650502-i7",
    )

subprojects {
    // One configuration for each runtime: the runtimes are versions of one module, and one
    // configuration would resolve them to the highest version alone.
    val runtimes =
        robolectricRuntimes.associateWith {
            configurations.detachedConfiguration(dependencies.create(it))
        }
    val runtimesFile = layout.buildDirectory.file("robolectric-deps.properties")
    val writeRuntimes =
        tasks.register<WriteProperties>("writeRobolectricRuntimes") {
            destinationFile = runtimesFile
            runtimes.forEach { (name, jar) -> property(name, provider { jar.singleFile.absolutePath }) }
        }
    tasks.withType<Test>().configureEach {
        val usesRobolectric =
            project.configurations.findByName("testImplementation")?.dependencies
                ?.any { it.group == "org.robolectric" && it.name == "robolectric" } == true
        if (usesRobolectric) {
            dependsOn(writeRuntimes)
            systemProperty("robolectric-deps.properties", runtimesFile.get().asFile.absolutePath)
        }
        // The configuration cache stores the task with its listeners, and it can store
        // neither an executor nor a reference to this script: the listener copies the
        // limit, and makes its watchdog when the run starts.
        val limitSeconds = testTimeoutSeconds
        addTestListener(
            object : TestListener {
                val started = java.util.concurrent.ConcurrentHashMap<String, Long>()

                @Transient
                var watchdog: java.util.concurrent.ScheduledExecutorService? = null

                override fun beforeSuite(suite: TestDescriptor) {
                    if (suite.parent != null) return
                    watchdog = java.util.concurrent.Executors.newSingleThreadScheduledExecutor { r ->
                        Thread(r, "test-timeout-watchdog").apply { isDaemon = true }
                    }.apply {
                        scheduleWithFixedDelay(
                            { killHungTest() },
                            5, 5, java.util.concurrent.TimeUnit.SECONDS,
                        )
                    }
                }

                override fun afterSuite(suite: TestDescriptor, result: TestResult) {
                    if (suite.parent != null) return
                    watchdog?.shutdownNow()
                    watchdog = null
                }

                override fun beforeTest(testDescriptor: TestDescriptor) {
                    started["${testDescriptor.className}.${testDescriptor.name}"] = System.nanoTime()
                }

                override fun afterTest(testDescriptor: TestDescriptor, result: TestResult) {
                    started.remove("${testDescriptor.className}.${testDescriptor.name}")
                }

                fun killHungTest() {
                    val limit = java.util.concurrent.TimeUnit.SECONDS.toNanos(limitSeconds)
                    val hung = started.entries.firstOrNull { System.nanoTime() - it.value > limit } ?: return
                    org.gradle.api.logging.Logging.getLogger("test-timeout-watchdog")
                        .error("TEST TIMEOUT: ${hung.key} ran longer than ${limitSeconds}s; killing the test JVM")
                    val workers = ProcessHandle.current().descendants()
                        .filter { it.info().commandLine().orElse("").contains("Gradle Test Executor") }
                        .toList()
                    workers.forEach { ProcessBuilder("kill", "-QUIT", it.pid().toString()).start().waitFor() }
                    Thread.sleep(3_000)
                    workers.forEach { it.destroyForcibly() }
                    started.clear()
                }
            },
        )
    }
}
