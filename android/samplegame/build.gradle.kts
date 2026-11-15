plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.entropic.sample"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.entropic.sample"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "1.0"
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    flavorDimensions += "game"

    productFlavors {
        create("one") {
            dimension = "game"
            applicationIdSuffix = ".one"
            resValue("string", "app_name", "Asphalt 9")
        }
        create("two") {
            dimension = "game"
            applicationIdSuffix = ".two"
            resValue("string", "app_name", "Stardew Valley")
        }
        create("three") {
            dimension = "game"
            applicationIdSuffix = ".three"
            resValue("string", "app_name", "Dead Cells")
        }
        create("four") {
            dimension = "game"
            applicationIdSuffix = ".four"
            resValue("string", "app_name", "Vampire Survivors")
        }
        create("five") {
            dimension = "game"
            applicationIdSuffix = ".five"
            resValue("string", "app_name", "Genshin Impact")
        }
    }
}
