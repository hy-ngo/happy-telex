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

android {
    namespace = "dev.gethappy.happytelex"
    compileSdk = 35
    ndkVersion = "27.2.12479018"

    defaultConfig {
        applicationId = "dev.gethappy.happytelex"
        minSdk = 26
        targetSdk = 35
        versionCode = commitCount
        versionName = "0.1.0"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"

        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64")
        }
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

    buildTypes {
        release {
            isMinifyEnabled = false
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
