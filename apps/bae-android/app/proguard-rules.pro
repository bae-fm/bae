# R8's rules for the release build, on top of the rules the AndroidX, Compose,
# Media3, Sentry and Play services libraries ship with their AARs.

# Stack traces keep their file and line, which Sentry and logcat show.
-keepattributes SourceFile,LineNumberTable,Signature,InnerClasses,EnclosingMethod,*Annotation*

# A bug's event names its error's class in its message, and Sentry restores a
# renamed class in a stack frame but not in a message.
-keepnames class * extends java.lang.Throwable

# JNA reads the generated bindings by reflection: it calls the library
# interfaces through proxies, fills Structure fields by name and calls Callback
# methods by name.
-dontwarn java.awt.**
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { public *; }
-keep class uniffi.** { *; }

# Rust looks these classes and methods up by name through JNI.
-keep class io.crates.keyring.** { *; }
-keep class fm.coven.** { *; }
-keep class org.rustls.platformverifier.** { *; }
-keep class com.google.android.gms.auth.blockstore.** { *; }
-keep class com.google.android.gms.tasks.Tasks { *; }
-keep class com.google.android.gms.common.GoogleApiAvailability { *; }

# The full edition's Block Store classes are absent from baeium's APK.
-dontwarn com.google.android.gms.**
