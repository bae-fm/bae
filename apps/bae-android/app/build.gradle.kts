import com.android.build.api.variant.ApplicationAndroidComponentsExtension
import fm.bae.build.logo.writeLogoDrawables
import org.gradle.api.tasks.testing.TestDescriptor
import org.gradle.api.tasks.testing.TestResult

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

// The checkout's root, two folders above the app's.
val repositoryRoot = rootDir.parentFile.parentFile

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
        // can't install an APK that lacks it.
        ndk {
            abiFilters += toolchain("abis").split(",")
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
            // R8 shrinks, optimizes and renames the shipped app's code, and resource
            // shrinking drops what no code or keep rule names (res/raw/keep.xml).
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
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
        getByName("test").resources.srcDir(repositoryRoot.resolve("design/system/assets/Artwork"))
        // The theme build-android.sh generates from design/theme.toml.
        getByName("main") {
            java.srcDir("generated/theme/kotlin")
            res.srcDir("generated/theme/res")
        }
    }
}

// The types Compose treats as stable, as Bazel's build names them (bazel/android).
composeCompiler {
    stabilityConfigurationFile = rootProject.layout.projectDirectory.file("../../bazel/android/compose_stability.conf")
}

// The sheep and the word as vector drawables, still and floating, converted at build from
// the design's own files (icon-source.svg and design/system/assets/Logos/bae-word.svg) by
// buildSrc's writeLogoDrawables (bazel/android/logo/LogoDrawables.kt).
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
        writeLogoDrawables(sheep.get().asFile, word.get().asFile, outputDir.get().asFile)
    }
}

val logoDrawables =
    tasks.register<LogoDrawables>("logoDrawables") {
        val repository = repositoryRoot
        sheep.set(repository.resolve("icon-source.svg"))
        word.set(repository.resolve("design/system/assets/Logos/bae-word.svg"))
        outputDir.set(layout.buildDirectory.dir("generated/logo/res"))
    }

// The shots harness, the Kotlin code that takes the shots inside the unit tests, as the
// shots-harness on PATH writes it. The shots are unit tests, so every compile of those needs it.
abstract class ShotsHarness : DefaultTask() {
    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @get:Inject
    abstract val processes: ExecOperations

    @TaskAction
    fun write() {
        processes.exec {
            // env finds shots-harness on this build's PATH. A program named alone is found on the PATH that the
            // Gradle daemon's JVM started with, so a daemon would run the shots-harness of the build that started it.
            commandLine("/usr/bin/env", "shots-harness", "android", "--into", outputDir.get().asFile.path)
        }
    }
}

val shotsHarness =
    tasks.register<ShotsHarness>("shotsHarness") {
        // Gradle sees no input that says which shots-harness is installed, so the task always runs.
        // shots-harness rewrites no file of a folder that already holds its harness.
        outputs.upToDateWhen { false }
    }

extensions.configure<ApplicationAndroidComponentsExtension> {
    onVariants { variant ->
        variant.sources.res?.addGeneratedSourceDirectory(logoDrawables, LogoDrawables::outputDir)
        variant.unitTest?.sources?.java?.addGeneratedSourceDirectory(shotsHarness, ShotsHarness::outputDir)
    }
}

tasks.withType<Test>().configureEach {
    // The bridge built for this machine as the phones' build (bae-bridge/build-android-host.sh), which the bindings
    // load through JNA by the library's name when a test drives the app over the real core.
    systemProperty(
        "jna.library.path",
        repositoryRoot.resolve("${toolchain("hostBridgeTargetDir")}/debug").path,
    )
    // On a Mac that library finds FFmpeg's and libvips's by @rpath, which it names no folder for: the dists'
    // folders, which .cargo/config.toml and bae-pictures' build put on cargo's own runs' paths, go on the test
    // JVM's fallback path. On Linux CI's setup puts them on LD_LIBRARY_PATH.
    environment(
        "DYLD_FALLBACK_LIBRARY_PATH",
        listOf("bae-ffmpeg/dist/lib", "bae-libvips/dist/lib").joinToString(":") { repositoryRoot.resolve(it).path },
    )
    // The test sources, which RobolectricRunnerGuardTest reads.
    systemProperty("bae.testSources", projectDir.resolve("src").path)
    // A failing test's message, not only its exception's name, so a shot that fails says why.
    testLogging { exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL }
    // Each test's time, so CI logs show the Android tests' times as the other platforms' do.
    afterTest(
        KotlinClosure2<TestDescriptor, TestResult, Unit>({ test, result ->
            println("TEST TIME ${result.endTime - result.startTime} ms ${result.resultType} ${test.className}.${test.name}")
        }),
    )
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
    // on Android. The full edition's bridge builds coven with its `block-store`
    // feature, which loads these classes whenever it builds the keychain, so
    // opening, creating or restoring a library fails without them. baeium's
    // bridge leaves the feature off, and its APK carries nothing of Google's
    // for the keychain.
    "fullImplementation"("com.google.android.gms:play-services-auth-blockstore:16.4.0")
    // MainActivity's registerForActivityResult needs Fragment 1.3.0 or later:
    // older Fragment versions handle activity results with their own request
    // codes and drop permission results. Block Store's Play services libraries
    // ask for 1.1.0 in the full edition.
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
