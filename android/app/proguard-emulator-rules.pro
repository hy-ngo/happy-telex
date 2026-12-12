# Only for the emulatorTest build (D60). The device tests call into the app
# and the Kotlin library directly, and cannot follow R8's renaming, so the
# app's own classes and the Kotlin library are kept as they are here. The
# rest of the trimming, and proguard-rules.pro (the names the C layer
# needs), are the same as in the release build that ships.
-keep class dev.gethappy.happytelex.** { *; }
-keep class kotlin.** { *; }
