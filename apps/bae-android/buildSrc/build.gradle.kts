// The code the app's build script calls: the logo's vector drawables
// (bazel/android/logo/LogoDrawables.kt), which Bazel's build runs too.
plugins {
    `kotlin-dsl`
}

repositories {
    google()
    mavenCentral()
}

dependencies {
    // Android's own SVG-to-vector converter, at the version AGP 8.7.3 is built with.
    implementation("com.android.tools:sdk-common:31.7.3")
}

sourceSets {
    main {
        kotlin.srcDir("../../../bazel/android/logo")
    }
}
