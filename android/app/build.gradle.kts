plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

// The repository root: the Rust core lives in ../core.
val repoRoot: File = rootProject.projectDir.parentFile
val rustOut = layout.buildDirectory.dir("rust")

// Build number: commits on the branch, as for the Mac app.
val commitCount: Int = providers.exec {
    commandLine("git", "-C", repoRoot.absolutePath, "rev-list", "--count", "HEAD")
    isIgnoreExitValue = true
}.standardOutput.asText.map { it.trim().toIntOrNull() ?: 1 }.getOrElse(1)

// The project's release key (D63). It lives outside the repository: CI takes it
// from GitHub secrets, a computer from these two variables. Without them the
// release build is signed with this machine's debug key.
val releaseKeystore: String? = System.getenv("HAPPYTELEX_KEYSTORE")?.takeIf { it.isNotEmpty() }

android {
    namespace = "dev.gethappy.happytelex"
    compileSdk = 35
    ndkVersion = "27.2.12479018"

    defaultConfig {
        applicationId = "dev.gethappy.happytelex"
        minSdk = 26
        targetSdk = 35
        versionCode = commitCount
        versionName = "0.1.10"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"

        externalNativeBuild {
            cmake {
                arguments += listOf(
                    "-DRUST_LIB_DIR=${rustOut.get().asFile.absolutePath}",
                    "-DCORE_INCLUDE_DIR=${repoRoot.resolve("core/include").absolutePath}",
                )
            }
        }
    }

    externalNativeBuild {
        cmake {
            path = file("src/main/cpp/CMakeLists.txt")
            version = "3.22.1"
        }
    }

    signingConfigs {
        if (releaseKeystore != null) {
            create("release") {
                storeFile = file(releaseKeystore)
                storePassword = System.getenv("HAPPYTELEX_KEYSTORE_PASSWORD")
                keyAlias = "happytelex"
                // keytool's PKCS12 files use one password for both.
                keyPassword = storePassword
            }
        }
    }

    // The device tests run against a build trimmed by R8 like the one that
    // ships, so a trimming mistake fails in CI and not on a phone (D60).
    testBuildType = "emulatorTest"

    buildTypes {
        // For working on a computer: every processor, the emulator's too.
        debug {
            ndk { abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64") }
        }
        // For phones (D60): not debuggable (Android runs debug apps slower),
        // trimmed by R8, phone processors only. Signed with the project's
        // release key when it is available (D63).
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            testProguardFiles("proguard-test-rules.pro")
            signingConfig = signingConfigs.findByName("release") ?: signingConfigs.getByName("debug")
            ndk { abiFilters += listOf("arm64-v8a", "armeabi-v7a") }
        }
        // The release build for the CI emulator's device tests: the same
        // trimming, plus the Kotlin library the tests call into (the app
        // itself does not need all of it) and the emulator's x86_64 engine.
        create("emulatorTest") {
            initWith(getByName("release"))
            signingConfig = signingConfigs.getByName("debug")
            proguardFile("proguard-emulator-rules.pro")
            ndk {
                abiFilters.clear()
                abiFilters += "x86_64"
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }

    // The engine's own case files run on the device too (EngineCasesTest).
    sourceSets.getByName("androidTest").assets.srcDir(layout.buildDirectory.dir("generated/telexCases"))
}

// The Rust core, as a static library per ABI (scripts/build-android-core.sh).
val buildRustCore by tasks.registering(Exec::class) {
    description = "Builds the Rust core for every Android ABI."
    workingDir = repoRoot
    commandLine("bash", repoRoot.resolve("scripts/build-android-core.sh").absolutePath, rustOut.get().asFile.absolutePath)
    inputs.dir(repoRoot.resolve("core/src"))
    inputs.file(repoRoot.resolve("core/Cargo.toml"))
    inputs.file(repoRoot.resolve("Cargo.lock"))
    inputs.file(repoRoot.resolve("scripts/build-android-core.sh"))
    outputs.dir(rustOut)
}

val copyTelexCases by tasks.registering(Copy::class) {
    from(repoRoot.resolve("core/tests")) {
        include("cases.tsv", "corpus.tsv")
    }
    into(layout.buildDirectory.dir("generated/telexCases"))
}

tasks.configureEach {
    if (name.contains("CMake")) dependsOn(buildRustCore)
    if (name.contains("AndroidTestAssets")) dependsOn(copyTelexCases)
}

dependencies {
    testImplementation("junit:junit:4.13.2")

    androidTestImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test:runner:1.6.2")
    androidTestImplementation("androidx.test:rules:1.6.1")
    androidTestImplementation("androidx.test.ext:junit:1.2.1")
    androidTestImplementation("androidx.test.uiautomator:uiautomator:2.3.0")
}
