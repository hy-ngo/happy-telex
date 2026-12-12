# The C layer (src/main/cpp/happy_telex_jni.c) finds NativeBridge's methods
# by name. The default rules keep native method names; this keeps the class
# name too, so the library always links.
-keep class dev.gethappy.happytelex.core.NativeBridge { *; }
