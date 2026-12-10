import com.android.build.api.variant.ApplicationAndroidComponentsExtension
import com.android.ide.common.vectordrawable.Svg2Vector
import org.gradle.api.tasks.testing.TestDescriptor
import org.gradle.api.tasks.testing.TestResult

buildscript {
    repositories {
        google()
        mavenCentral()
    }
    dependencies {
        // Android's own SVG-to-vector converter, at the version AGP 8.7.3 is built with.
        classpath("com.android.tools:sdk-common:31.7.3")
    }
}

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

// CI injects these for release builds; local builds get dev markers.
val baeVersionName = System.getenv("BAE_VERSION") ?: "0.0-dev"
val baeVersionCode = (System.getenv("BAE_VERSION_CODE") ?: "1").toInt()
val baeGitCommit = System.getenv("BAE_GIT_COMMIT") ?: "dev"
val baeCovenRev = System.getenv("BAE_COVEN_REV") ?: "dev"
val baeEnvironment = System.getenv("BAE_ENVIRONMENT")
val baeDatadogSite = System.getenv("BAE_DATADOG_SITE")
val baeDatadogClientToken = System.getenv("BAE_DATADOG_CLIENT_TOKEN")
val baeSentryDsn = System.getenv("BAE_SENTRY_DSN")
val releaseKeystore = System.getenv("ANDROID_KEYSTORE_FILE")

fun buildConfigString(value: String?): String =
    value?.let { "\"${it.replace("\\", "\\\\").replace("\"", "\\\"")}\"" } ?: "null"

// The toolchain versions, written once in gradle.properties.
fun toolchain(name: String): String = providers.gradleProperty("bae.$name").get()
val javaVersion = toolchain("javaVersion")

android {
    namespace = "fm.bae.app"
    compileSdk = toolchain("compileSdk").toInt()
    buildToolsVersion = toolchain("buildToolsVersion")
    ndkVersion = toolchain("ndkVersion")

    defaultConfig {
        applicationId = "fm.bae.app"
        minSdk = toolchain("minSdk").toInt()
        targetSdk = toolchain("targetSdk").toInt()
        versionCode = baeVersionCode
        versionName = baeVersionName

        buildConfigField("String", "BAE_GIT_COMMIT", "\"$baeGitCommit\"")
        buildConfigField("String", "BAE_COVEN_REV", "\"$baeCovenRev\"")
        buildConfigField("String", "BAE_ENVIRONMENT", buildConfigString(baeEnvironment))
        buildConfigField("String", "BAE_DATADOG_SITE", buildConfigString(baeDatadogSite))
        buildConfigField("String", "BAE_DATADOG_CLIENT_TOKEN", buildConfigString(baeDatadogClientToken))
        buildConfigField("String", "BAE_SENTRY_DSN", buildConfigString(baeSentryDsn))

        // The launcher label; baeium overrides it.
        manifestPlaceholders["appLabel"] = "bae"

        // The applicationId res/xml/shortcuts.xml targets, as a string resource since
        // res/xml can't read the manifest placeholder.
        resValue("string", "shortcut_target_package", "fm.bae.app")

        // Only the ABIs the bridge is built for, so a device of another ABI
        // can't install an APK that lacks it. run.sh passes -Pbae.abi to
        // package only the connected device's.
        ndk {
            abiFilters +=
                (project.findProperty("bae.abi") as String?)?.let { listOf(it) }
                    ?: toolchain("abis").split(",")
        }
    }

    flavorDimensions += "edition"
    productFlavors {
        // The complete app. Its OAuth redirect scheme is read from the gitignored
        // src/full/assets/oauth-creds.json, with an inert placeholder when it's absent.
        create("full") {
            dimension = "edition"
            buildConfigField("String", "BAE_EDITION", "\"bae\"")
            val oauthCreds = file("src/full/assets/oauth-creds.json")
            val redirectScheme =
                if (oauthCreds.exists()) {
                    Regex(""""redirect_uri"\s*:\s*"([^:"\s]+):""")
                        .find(oauthCreds.readText())
                        ?.groupValues
                        ?.getOrNull(1)
                } else {
                    null
                }
            manifestPlaceholders["oauthRedirectScheme"] =
                redirectScheme ?: "fm.bae.oauth.unconfigured"
        }
        // S3-only: its bindings lack the OAuth functions, src/baeium supplies a null
        // OAuthLinker, and no credentials are read.
        create("baeium") {
            dimension = "edition"
            buildConfigField("String", "BAE_EDITION", "\"baeium\"")
            manifestPlaceholders["oauthRedirectScheme"] = "fm.bae.oauth.unconfigured"
            // Installs beside the full build as its own app.
            applicationIdSuffix = ".baeium"
            manifestPlaceholders["appLabel"] = "baeium"
            resValue("string", "shortcut_target_package", "fm.bae.app.baeium")
        }
    }

    signingConfigs {
        // Signs a release only when CI supplies the keystore.
        if (releaseKeystore != null) {
            create("release") {
                storeFile = file(releaseKeystore)
                storePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("ANDROID_KEY_ALIAS")
                keyPassword = System.getenv("ANDROID_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            if (releaseKeystore != null) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.toVersion(javaVersion)
        targetCompatibility = JavaVersion.toVersion(javaVersion)
    }

    kotlinOptions {
        jvmTarget = javaVersion
    }

    packaging {
        // JNA ships libraries for ABIs the NDK dropped, which Gradle's strip
        // step can't handle; abiFilters leaves them out of the APK anyway.
        jniLibs.excludes += listOf("lib/armeabi/**", "lib/mips/**", "lib/mips64/**")
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    testOptions {
        // android.util.Log returns defaults so JVM tests don't need Robolectric.
        unitTests.isReturnDefaultValues = true
        // Robolectric needs the merged manifest and resources;
        // src/test/resources/robolectric.properties replaces the Application.
        unitTests.isIncludeAndroidResources = true
    }

    lint {
        abortOnError = true
        // Only errors fail the build.
        warningsAsErrors = false
    }

    sourceSets {
        getByName("test").resources.srcDir(rootDir.parentFile.resolve("design/system/assets/Artwork"))
        // The theme build-android.sh generates from design/theme.toml.
        getByName("main") {
            java.srcDir("generated/theme/kotlin")
            res.srcDir("generated/theme/res")
        }
    }
}

// The sheep and the word as vector drawables, converted at build from the design's own
// files (icon-source.svg and design/system/assets/Logos/bae-word.svg), so each has one
// copy to edit. A drawing the converter can't carry whole fails the build.
//
// Each also gets a floating copy, logo_sheep_float and logo_word_float: an animated vector
// that Android's render thread plays, with the float of the design system's Logo
// (design/system/components/src/shared/35-logo.css). The piece rises by a share of its
// height and back every 6 seconds and tilts 2 degrees each way every 7.3, both eased as a
// cosine, the word 2 seconds behind the sheep and tilted back until its time comes. Its
// drawing has room on every side, a share of its size, so the piece floats inside its own
// bounds; Logo draws it that much larger than the still piece.
abstract class LogoDrawables : DefaultTask() {
    @get:InputFile
    @get:PathSensitive(PathSensitivity.NONE)
    abstract val sheep: RegularFileProperty

    @get:InputFile
    @get:PathSensitive(PathSensitivity.NONE)
    abstract val word: RegularFileProperty

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @TaskAction
    fun convert() {
        val drawable = outputDir.get().asFile.resolve("drawable")
        drawable.deleteRecursively()
        drawable.mkdirs()
        convert(sheep.get().asFile, drawable.resolve("logo_sheep.xml"))
        convert(word.get().asFile, drawable.resolve("logo_word.xml"))
        float(drawable, "logo_sheep", rise = 0.04, delayMillis = 0)
        float(drawable, "logo_word", rise = 0.15, delayMillis = 2000)
    }

    /**
     * Writes [name]_float_drawing, the drawing [name] with room around it and its parts in a group
     * named "float" that turns about the drawing's middle, and [name]_float, the animated vector
     * that floats that group: up by [rise] of the drawing's height, [delayMillis] behind.
     */
    private fun float(
        drawable: File,
        name: String,
        rise: Double,
        delayMillis: Long,
    ) {
        val android = "http://schemas.android.com/apk/res/android"
        val document =
            javax.xml.parsers.DocumentBuilderFactory
                .newInstance()
                .apply { isNamespaceAware = true }
                .newDocumentBuilder()
                .parse(drawable.resolve("$name.xml"))
        val vector = document.documentElement
        fun number(attribute: String) = vector.getAttributeNS(android, attribute).removeSuffix("dp").toDouble()
        fun set(
            element: org.w3c.dom.Element,
            attribute: String,
            value: Any,
        ) = element.setAttributeNS(android, "android:$attribute", value.toString())
        val width = number("viewportWidth")
        val height = number("viewportHeight")
        val roomX = width * ROOM
        val roomY = height * ROOM
        val float = document.createElementNS(null, "group")
        set(float, "name", "float")
        set(float, "pivotX", roomX + width / 2)
        set(float, "pivotY", roomY + height / 2)
        val placed = document.createElementNS(null, "group")
        set(placed, "translateX", roomX)
        set(placed, "translateY", roomY)
        while (vector.hasChildNodes()) placed.appendChild(vector.firstChild)
        float.appendChild(placed)
        vector.appendChild(float)
        set(vector, "viewportWidth", width + 2 * roomX)
        set(vector, "viewportHeight", height + 2 * roomY)
        set(vector, "width", "${number("width") * (1 + 2 * ROOM)}dp")
        set(vector, "height", "${number("height") * (1 + 2 * ROOM)}dp")
        javax.xml.transform.TransformerFactory
            .newInstance()
            .newTransformer()
            .transform(
                javax.xml.transform.dom.DOMSource(document),
                javax.xml.transform.stream.StreamResult(drawable.resolve("${name}_float_drawing.xml")),
            )

        fun swing(
            property: String,
            from: Double,
            to: Double,
            millis: Long,
        ) = """
            <objectAnimator
                android:propertyName="$property"
                android:valueFrom="$from"
                android:valueTo="$to"
                android:valueType="floatType"
                android:duration="$millis"
                android:startOffset="$delayMillis"
                android:repeatCount="infinite"
                android:repeatMode="reverse"
                android:interpolator="@android:anim/accelerate_decelerate_interpolator" />"""
        // Until its time comes, a piece behind is tilted back, where its swing starts.
        val waiting =
            if (delayMillis == 0L) {
                ""
            } else {
                """
            <objectAnimator
                android:propertyName="rotation"
                android:valueFrom="${-TILT_DEGREES}"
                android:valueTo="${-TILT_DEGREES}"
                android:valueType="floatType"
                android:duration="$delayMillis" />"""
            }
        drawable.resolve("${name}_float.xml").writeText(
            """<?xml version="1.0" encoding="utf-8"?>
<animated-vector xmlns:android="$android"
    xmlns:aapt="http://schemas.android.com/aapt"
    android:drawable="@drawable/${name}_float_drawing">
    <target android:name="float">
        <aapt:attr name="android:animation">
            <set android:ordering="together">""" +
                swing("translateY", 0.0, -rise * height, RISE_MILLIS / 2) +
                waiting +
                swing("rotation", -TILT_DEGREES, TILT_DEGREES, TILT_MILLIS / 2) +
                """
            </set>
        </aapt:attr>
    </target>
</animated-vector>
""",
        )
    }

    private companion object {
        /** The room on each side of a floating piece's drawing, as a share of its width or height. */
        const val ROOM = 0.3
        const val RISE_MILLIS = 6000L
        const val TILT_MILLIS = 7300L
        const val TILT_DEGREES = 2.0
    }

    private fun convert(svg: File, xml: File) {
        val problems = xml.outputStream().use { Svg2Vector.parseSvgToXml(svg.toPath(), it) }
        check(problems.isEmpty()) { "${svg.name} did not convert whole: $problems" }
    }
}

val logoDrawables =
    tasks.register<LogoDrawables>("logoDrawables") {
        val repository = rootDir.parentFile
        sheep.set(repository.resolve("icon-source.svg"))
        word.set(repository.resolve("design/system/assets/Logos/bae-word.svg"))
        outputDir.set(layout.buildDirectory.dir("generated/logo/res"))
    }

// The shots harness, the Kotlin code that takes the shots inside the unit tests, as the
// builds on PATH writes it. The shots are unit tests, so every compile of those needs it.
// Bazel's build (bazel/android) names the harness's folder with -Pbae.shotsHarness, and
// the task copies the harness from there instead.
abstract class ShotsHarness : DefaultTask() {
    @get:InputDirectory
    @get:Optional
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val source: DirectoryProperty

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @get:Inject
    abstract val processes: ExecOperations

    @get:Inject
    abstract val files: FileSystemOperations

    @TaskAction
    fun write() {
        if (source.isPresent) {
            files.sync {
                from(source)
                into(outputDir)
            }
            return
        }
        processes.exec {
            // env finds builds on this build's PATH. A program named alone is found on the PATH that the
            // Gradle daemon's JVM started with, so a daemon would run the builds of the build that started it.
            commandLine("/usr/bin/env", "builds", "shots", "harness", "--into", outputDir.get().asFile.path, "android")
        }
    }
}

val shotsHarness =
    tasks.register<ShotsHarness>("shotsHarness") {
        providers.gradleProperty("bae.shotsHarness").orNull?.let { source.set(file(it)) }
        // Without a source folder, Gradle sees no input that says which builds is installed, so
        // the task always runs. builds rewrites no file of a folder that already holds its harness.
        val fromBuilds = !source.isPresent
        outputs.upToDateWhen { !fromBuilds }
    }

extensions.configure<ApplicationAndroidComponentsExtension> {
    onVariants { variant ->
        variant.sources.res?.addGeneratedSourceDirectory(logoDrawables, LogoDrawables::outputDir)
        variant.unitTest?.sources?.java?.addGeneratedSourceDirectory(shotsHarness, ShotsHarness::outputDir)
    }
}

// bae-android/shots-capture.sh passes -Pbuilds.shotsDir=<dir>: the shot tests then write
// <board>@android.png there; without it they skip, so the ordinary unit test run
// draws nothing. -Pbuilds.shotsSelect=<prefixes> (comma-separated board names' starts)
// limits the boards drawn. -Pbuilds.shotsBoardSizes=<file> names the JSON of each component board's size.
// The shots harness reads each as the system property of the same name.
tasks.withType<Test>().configureEach {
    // The bridge built for this machine as the phones' build (bae-bridge/build-android-host.sh), which the bindings
    // load through JNA by the library's name when a test drives the app over the real core.
    systemProperty(
        "jna.library.path",
        rootDir.parentFile.resolve("${toolchain("hostBridgeTargetDir")}/debug").path,
    )
    // On a Mac that library finds FFmpeg's and libvips's by @rpath, which it names no folder for: the dists'
    // folders, which .cargo/config.toml and bae-pictures' build put on cargo's own runs' paths, go on the test
    // JVM's fallback path. On Linux CI's setup puts them on LD_LIBRARY_PATH.
    environment(
        "DYLD_FALLBACK_LIBRARY_PATH",
        listOf("bae-ffmpeg/dist/lib", "bae-libvips/dist/lib").joinToString(":") { rootDir.parentFile.resolve(it).path },
    )
    // A failing test's message, not only its exception's name, so a shot that fails says why.
    testLogging { exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL }
    // Each test's time, so CI logs show the Android tests' times as the other platforms' do.
    afterTest(
        KotlinClosure2<TestDescriptor, TestResult, Unit>({ test, result ->
            println("TEST TIME ${result.endTime - result.startTime} ms ${result.resultType} ${test.className}.${test.name}")
        }),
    )
    providers.gradleProperty("builds.shotsDir").orNull?.let { dir ->
        systemProperty("builds.shotsDir", dir)
        listOf("builds.shotsSelect", "builds.shotsBoardSizes").forEach { name ->
            providers.gradleProperty(name).orNull?.let { systemProperty(name, it) }
        }
        outputs.upToDateWhen { false }
    }
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2026.06.01")
    implementation(composeBom)
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.ui:ui-tooling-preview")
    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.core:core-ktx:1.16.0")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.8.7")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.8.7")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.8.7")
    implementation("androidx.lifecycle:lifecycle-process:2.8.7")
    // The generated bindings, each edition its own, the one module that
    // reads the bridge's fast values, and the one module that pulls values
    // from the bridge's subscriptions.
    implementation(project(":bridge"))
    implementation(project(":fastvalues"))
    implementation(project(":screensubscription"))
    // The JVM half of the Rust TLS verifier, located through Cargo metadata by
    // settings.gradle.
    implementation(nativeDeps.rustls.platform.verifier)
    // coven's Android library, located through Cargo metadata by
    // settings.gradle: the class that takes the platform's network callbacks,
    // with the ACCESS_NETWORK_STATE its manifest asks for. Opening a library
    // fails without it.
    implementation(nativeDeps.coven.network)
    // Google's Block Store, where coven keeps the person's saved restore codes
    // on Android. coven loads its classes whenever it builds the keychain, so
    // opening, creating or restoring a library fails without them.
    implementation("com.google.android.gms:play-services-auth-blockstore:16.4.0")
    // Block Store's Play services libraries put androidx.fragment 1.1.0 on the
    // compile classpath. MainActivity's registerForActivityResult needs
    // Fragment 1.3.0 or later alongside it: older Fragment versions handle
    // activity results with their own request codes and drop permission
    // results.
    implementation("androidx.fragment:fragment:1.8.9")
    implementation("androidx.camera:camera-camera2:1.4.2")
    implementation("androidx.camera:camera-lifecycle:1.4.2")
    implementation("androidx.camera:camera-view:1.4.2")
    implementation("com.google.zxing:core:3.5.3")
    implementation("androidx.media3:media3-session:1.7.1")
    // The now-playing home-screen widget.
    implementation("androidx.glance:glance-appwidget:1.1.1")
    implementation("androidx.glance:glance-material3:1.1.1")
    // Reads the orientation tag of cover and booklet photos.
    implementation("androidx.exifinterface:exifinterface:1.4.2")
    implementation("sh.calvin.reorderable:reorderable:2.4.0")
    implementation("androidx.browser:browser:1.8.0")
    implementation("io.sentry:sentry-android-ndk:8.16.0")
    debugImplementation("androidx.compose.ui:ui-tooling")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
    testImplementation("junit:junit:4.13.2")
    // JNA's jar, whose native dispatch library loads on this machine's JVM: the bridge module's AAR carries only
    // Android's.
    testImplementation("net.java.dev.jna:jna:5.15.0")
    testImplementation("org.jetbrains.kotlinx:kotlinx-coroutines-test:1.8.0")
    testImplementation("org.robolectric:robolectric:4.15.1")
    testImplementation("androidx.compose.ui:ui-test-junit4")
    // Draws a shot's real composable to a PNG in a Robolectric test: the shots harness
    // calls captureRoboImage and reads nothing from Roborazzi's plugin.
    testImplementation("io.github.takahirom.roborazzi:roborazzi:1.32.0")
    testImplementation("io.github.takahirom.roborazzi:roborazzi-compose:1.32.0")
}
