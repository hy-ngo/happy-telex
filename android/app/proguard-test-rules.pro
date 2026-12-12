# The device-test APK, built against the trimmed app (D60). The test
# libraries refer to annotations that exist only at compile time, and the
# test runner finds tests by name: keep the test code whole.
-dontwarn com.google.errorprone.annotations.**
-keep class dev.gethappy.happytelex.**Test { *; }
-keep class androidx.test.** { *; }
-keep class org.junit.** { *; }
-keep class junit.** { *; }
