pluginManagement {
    val flutterSdkPath =
        run {
            val properties = java.util.Properties()
            file("local.properties").inputStream().use { properties.load(it) }
            val flutterSdkPath = properties.getProperty("flutter.sdk")
            require(flutterSdkPath != null) { "flutter.sdk not set in local.properties" }
            flutterSdkPath
        }

    includeBuild("$flutterSdkPath/packages/flutter_tools/gradle")

    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

plugins {
    id("dev.flutter.flutter-plugin-loader") version "1.0.0"
    // AGP 8.x / Gradle 8.x (see gradle-wrapper.properties), on purpose: this
    // example is how CI keeps building the package for AGP 8 apps. The
    // vendored cargokit also builds with AGP 9 / Gradle 9, which Flutter 3.50
    // requires, as long as gradle.properties keeps android.newDsl=false
    // (cargokit/README); .github/workflows/flutter.yml builds a new Flutter
    // 3.50 app on AGP 9 beside this one.
    id("com.android.application") version "8.11.1" apply false
    id("org.jetbrains.kotlin.android") version "2.2.20" apply false
}

include(":app")
