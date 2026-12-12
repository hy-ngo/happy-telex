# Only for the emulatorTest build (D60): the device tests call Kotlin
# library code that the shipped app does not use, so R8 removes it there.
-keep class kotlin.** { *; }
