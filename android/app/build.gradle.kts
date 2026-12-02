import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

// Versi mengikuti Cargo.toml — di-generate oleh scripts/build-android.sh.
// Bila file belum ada (clone baru tanpa build), pakai nilai aman.
val versionProps = Properties().apply {
    rootProject.file("version.properties").takeIf { it.exists() }?.inputStream()?.use { load(it) }
}

android {
    namespace = "zhaamon.zhaa.web.id"
    compileSdk = 35

    defaultConfig {
        applicationId = "zhaamon.zhaa.web.id"
        minSdk = 24
        targetSdk = 35
        versionCode = versionProps.getProperty("versionCode")?.toIntOrNull() ?: 1
        versionName = versionProps.getProperty("versionName") ?: "0.0.0"

        // MVP: hanya ARM64 (HP Android modern).
        // Binary Rust-nya dikemas sebagai "native library" bernama
        // libzhaamon_server.so di jniLibs/arm64-v8a/ (lihat scripts/build-android.sh).
        ndk {
            abiFilters += "arm64-v8a"
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    // Wajib true: binary Rust (libzhaamon_server.so) harus diekstrak ke
    // nativeLibraryDir agar bisa dieksekusi langsung oleh MainActivity.
    // Default AGP 8 adalah false (lib di-map langsung dari APK, tidak executable).
    packaging {
        jniLibs {
            useLegacyPackaging = true
        }
    }
}
