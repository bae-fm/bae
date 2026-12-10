import groovy.json.JsonSlurper

pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

// The Maven repositories of the crates whose JVM halves the app packages:
// rustls-platform-verifier-android's maven folder and coven-foundation's
// android/maven folder, which holds coven's Android library, the class that
// takes the platform's network callbacks (fm.coven:coven-network). Bazel's
// build (bazel/android) names the folders of the crates it fetched with
// -Pbae.rustlsPlatformVerifierMaven and -Pbae.covenNetworkMaven; a build
// without them finds them through the bridge's Android dependency graph, as
// Cargo resolves it.
val bridgePackages by lazy {
    providers.exec {
        workingDir = rootDir.parentFile
        commandLine(
            "cargo",
            "metadata",
            "--format-version",
            "1",
            "--filter-platform",
            "aarch64-linux-android",
            "--manifest-path",
            "bae-bridge/Cargo.toml",
        )
    }.standardOutput.asText.map { metadata ->
        val packages =
            (JsonSlurper().parseText(metadata) as Map<*, *>)["packages"] as List<*>
        packages.map { it as Map<*, *> }
    }.get()
}

// The folder of the one crate named [name] in the bridge's Android graph.
fun bridgeCrateFolder(name: String): File {
    val crates = bridgePackages.filter { it["name"] == name }
    require(crates.size == 1) {
        "Android must contain one $name instance; found versions " + crates.map { it["version"] }
    }
    return file(crates.single()["manifest_path"] as String).parentFile
}

// A Maven repository and the one version of [module] (group/name) it holds.
fun mavenRepository(
    repository: File,
    module: String,
): Pair<File, String> {
    val versions =
        repository.resolve(module).listFiles { entry -> entry.isDirectory }
            ?.map { it.name }
            .orEmpty()
    require(versions.size == 1) { "$repository must hold one $module version; found $versions" }
    return Pair(repository, versions.single())
}

val rustlsPlatformVerifierAndroid =
    run {
        // Cargo's graph holds one verifier, whose JVM half the repository is.
        val repository =
            providers.gradleProperty("bae.rustlsPlatformVerifierMaven").orNull?.let(::file)
                ?: run {
                    bridgeCrateFolder("rustls-platform-verifier")
                    bridgeCrateFolder("rustls-platform-verifier-android").resolve("maven")
                }
        mavenRepository(repository, "org/rustls/rustls-platform-verifier")
    }

val covenNetwork =
    mavenRepository(
        providers.gradleProperty("bae.covenNetworkMaven").orNull?.let(::file)
            ?: bridgeCrateFolder("coven-foundation").resolve("android/maven"),
        "fm/coven/coven-network",
    )

dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
        // The verifier's AAR comes only from the Cargo checkout it was built
        // with, bae's fork, never from another repository's build of the
        // same version.
        exclusiveContent {
            forRepository {
                maven {
                    url = uri(rustlsPlatformVerifierAndroid.first)
                    metadataSources {
                        mavenPom()
                        artifact()
                    }
                }
            }
            filter { includeGroup("org.rustls") }
        }
        maven {
            url = uri(covenNetwork.first)
            metadataSources {
                mavenPom()
                artifact()
            }
        }
    }
    versionCatalogs {
        create("nativeDeps") {
            library(
                "rustls-platform-verifier",
                "org.rustls",
                "rustls-platform-verifier",
            ).version(rustlsPlatformVerifierAndroid.second)
            library("coven-network", "fm.coven", "coven-network").version(covenNetwork.second)
        }
    }
}

rootProject.name = "bae"
include(":app", ":bridge", ":fastvalues", ":screensubscription")
