# Builds libhappytelex_jni.so: the JNI layer linked with the Rust core.
# The core static library is built by scripts/build-android-core.sh (the
# Gradle task buildRustCore runs it) into RUST_LIB_DIR/<ABI>/.
cmake_minimum_required(VERSION 3.22.1)
project(happytelex_jni C)

if(NOT RUST_LIB_DIR OR NOT CORE_INCLUDE_DIR)
  message(FATAL_ERROR "RUST_LIB_DIR and CORE_INCLUDE_DIR must be set (see app/build.gradle.kts)")
endif()

add_library(happy_telex_core STATIC IMPORTED)
set_target_properties(happy_telex_core PROPERTIES
  IMPORTED_LOCATION ${RUST_LIB_DIR}/${ANDROID_ABI}/libhappy_telex_core.a)

add_library(happytelex_jni SHARED happy_telex_jni.c)
target_include_directories(happytelex_jni PRIVATE ${CORE_INCLUDE_DIR})
target_compile_options(happytelex_jni PRIVATE -Wall -Wextra -Werror)
# log, dl, m: what Rust's standard library needs on Android
# (`--print native-static-libs`). 16 KB pages: required on newer devices.
target_link_libraries(happytelex_jni happy_telex_core log dl m)
target_link_options(happytelex_jni PRIVATE
  -Wl,--gc-sections
  -Wl,--no-undefined
  -Wl,-z,max-page-size=16384)
