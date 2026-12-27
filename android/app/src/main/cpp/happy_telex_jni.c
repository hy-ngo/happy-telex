/*
 * JNI layer between the Android keyboard (NativeEngine.kt) and the Happy
 * Telex core's C interface (core/include/happy_telex.h).  MIT license.
 *
 * Only moves values across: every rule lives in the core. Typed text is
 * never logged. Nothing here allocates on the typing path: the action is
 * copied into arrays the Kotlin side allocated once.
 */
#include <jni.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "happy_telex.h"

#define FN(name) Java_dev_gethappy_happytelex_core_NativeBridge_##name

static HtEngine *engine_of(jlong handle) { return (HtEngine *)(intptr_t)handle; }

/* Copies an action into meta = {kind, backspaces, text_len} and text. */
static jint deliver(JNIEnv *env, int32_t rc, const HtAction *a, jintArray meta, jbyteArray text) {
    if (meta == NULL || text == NULL) return HT_ERR_NULL;
    if ((*env)->GetArrayLength(env, meta) < 3 ||
        (*env)->GetArrayLength(env, text) < HT_MAX_ACTION_BYTES) {
        return HT_ERR_BAD_LENGTH;
    }
    uint32_t len = a->text_len <= HT_MAX_ACTION_BYTES ? a->text_len : HT_MAX_ACTION_BYTES;
    jint m[3] = {(jint)a->kind, (jint)a->backspaces, (jint)len};
    (*env)->SetIntArrayRegion(env, meta, 0, 3, m);
    if (len > 0) (*env)->SetByteArrayRegion(env, text, 0, (jsize)len, (const jbyte *)a->text);
    return rc;
}

JNIEXPORT jlong JNICALL FN(create)(JNIEnv *env, jclass cls) {
    (void)env;
    (void)cls;
    HtEngine *engine = ht_engine_new();
    /* Password fields never reach the engine (TypingSession). */
    if (engine != NULL) (void)ht_set_fix_typos(engine, 1);
    return (jlong)(intptr_t)engine;
}

JNIEXPORT void JNICALL FN(free)(JNIEnv *env, jclass cls, jlong handle) {
    (void)env;
    (void)cls;
    ht_engine_free(engine_of(handle));
}

JNIEXPORT jint JNICALL FN(feedKey)(JNIEnv *env, jclass cls, jlong handle, jint code,
                                   jintArray meta, jbyteArray text) {
    (void)cls;
    HtAction a;
    int32_t rc = ht_feed_key(engine_of(handle), (uint32_t)code, &a);
    return deliver(env, rc, &a, meta, text);
}

JNIEXPORT jint JNICALL FN(feedBoundary)(JNIEnv *env, jclass cls, jlong handle, jint code,
                                        jintArray meta, jbyteArray text) {
    (void)cls;
    HtAction a;
    int32_t rc = ht_feed_boundary(engine_of(handle), (uint32_t)code, &a);
    return deliver(env, rc, &a, meta, text);
}

JNIEXPORT jint JNICALL FN(feedDelete)(JNIEnv *env, jclass cls, jlong handle, jintArray meta,
                                      jbyteArray text) {
    (void)cls;
    HtAction a;
    int32_t rc = ht_feed_delete(engine_of(handle), &a);
    return deliver(env, rc, &a, meta, text);
}

/* Index into codes of the key a tap near an edge means (D74); 0 on any error. */
JNIEXPORT jint JNICALL FN(chooseKey)(JNIEnv *env, jclass cls, jlong handle, jintArray codes) {
    (void)cls;
    if (codes == NULL) return 0;
    jsize n = (*env)->GetArrayLength(env, codes);
    if (n < 1 || n > HT_MAX_NEAR_KEYS) return 0;
    jint in[HT_MAX_NEAR_KEYS];
    uint32_t keys[HT_MAX_NEAR_KEYS];
    (*env)->GetIntArrayRegion(env, codes, 0, n, in);
    for (jsize i = 0; i < n; i++) keys[i] = (uint32_t)in[i];
    size_t chosen = 0;
    if (ht_choose_key(engine_of(handle), keys, (size_t)n, &chosen) != HT_OK) return 0;
    return (jint)chosen;
}

JNIEXPORT void JNICALL FN(reset)(JNIEnv *env, jclass cls, jlong handle) {
    (void)env;
    (void)cls;
    HtAction a;
    (void)ht_reset(engine_of(handle), &a);
}

/*
 * Learned words cross as text: one word per line, "word\tE" or "word\tV"
 * (LearnedCodec.kt). Words are lowercase ASCII, so modified UTF-8 is plain
 * ASCII here.
 */
JNIEXPORT jint JNICALL FN(learnedLoad)(JNIEnv *env, jclass cls, jlong handle, jstring encoded) {
    (void)cls;
    if (encoded == NULL) return 0;
    const char *s = (*env)->GetStringUTFChars(env, encoded, NULL);
    if (s == NULL) return 0;
    HtLearnedWord *words = calloc(HT_MAX_LEARNED, sizeof(HtLearnedWord));
    if (words == NULL) {
        (*env)->ReleaseStringUTFChars(env, encoded, s);
        return 0;
    }
    size_t count = 0;
    const char *p = s;
    while (*p != '\0' && count < HT_MAX_LEARNED) {
        const char *end = strchr(p, '\n');
        size_t line = end ? (size_t)(end - p) : strlen(p);
        const char *tab = memchr(p, '\t', line);
        if (tab != NULL && (size_t)(p + line - tab) == 2) {
            size_t wlen = (size_t)(tab - p);
            char r = tab[1];
            if (wlen > 0 && wlen <= HT_MAX_WORD_BYTES && (r == 'E' || r == 'V')) {
                HtLearnedWord *w = &words[count++];
                memcpy(w->word, p, wlen);
                w->word_len = (uint8_t)wlen;
                w->reading = r == 'V' ? HT_READING_VIETNAMESE : HT_READING_ENGLISH;
            }
        }
        if (end == NULL) break;
        p = end + 1;
    }
    (*env)->ReleaseStringUTFChars(env, encoded, s);
    size_t loaded = 0;
    int32_t rc = ht_learned_load(engine_of(handle), words, count, &loaded);
    free(words);
    return rc == HT_OK ? (jint)loaded : 0;
}

/* Returns the whole list once after learning changed it, else null. */
JNIEXPORT jstring JNICALL FN(learnedChanged)(JNIEnv *env, jclass cls, jlong handle) {
    (void)cls;
    HtLearnedWord words[HT_MAX_LEARNED];
    size_t count = 0;
    if (ht_learned_changed(engine_of(handle), words, HT_MAX_LEARNED, &count) != 1) return NULL;
    char *buf = malloc(count * (HT_MAX_WORD_BYTES + 3) + 1);
    if (buf == NULL) return NULL;
    size_t n = 0;
    for (size_t i = 0; i < count && i < HT_MAX_LEARNED; i++) {
        size_t wlen = words[i].word_len <= HT_MAX_WORD_BYTES ? words[i].word_len : HT_MAX_WORD_BYTES;
        memcpy(buf + n, words[i].word, wlen);
        n += wlen;
        buf[n++] = '\t';
        buf[n++] = words[i].reading == HT_READING_VIETNAMESE ? 'V' : 'E';
        buf[n++] = '\n';
    }
    buf[n] = '\0';
    jstring out = (*env)->NewStringUTF(env, buf);
    free(buf);
    return out;
}
