/* Calls the C interface end to end: types "tooi cos meeting" and applies the
 * actions like a shell would. Expected: "tôi có meeting". */
#include <stdio.h>
#include <string.h>
#include "happy_telex.h"

static char screen[512];
static size_t slen; /* bytes */

static void backspace(void) {
    while (slen > 0 && (screen[slen - 1] & 0xC0) == 0x80) slen--; /* continuation bytes */
    if (slen > 0) slen--;
}

static void apply(const HtAction *a, char key) {
    if (a->kind == HT_ACTION_PASS_THROUGH) { screen[slen++] = key; return; }
    for (uint32_t i = 0; i < a->backspaces; i++) backspace();
    memcpy(screen + slen, a->text, a->text_len);
    slen += a->text_len;
    if (a->kind == HT_ACTION_REPLACE_THEN_PASS) screen[slen++] = key;
}

#define CHECK(c) do { if (!(c)) { fprintf(stderr, "FAIL line %d: %s\n", __LINE__, #c); return 1; } } while (0)

int main(void) {
    HtEngine *e = ht_engine_new();
    CHECK(e != NULL);
    const char *keys = "tooi cos meeting ";
    HtAction a;
    for (const char *p = keys; *p; p++) {
        int32_t rc = (*p == ' ') ? ht_feed_boundary(e, (uint32_t)*p, &a)
                                 : ht_feed_key(e, (uint32_t)*p, &a);
        CHECK(rc == HT_OK);
        apply(&a, *p);
    }
    screen[slen] = 0;
    CHECK(strcmp(screen, "t\xc3\xb4i c\xc3\xb3 meeting ") == 0);

    /* Bad input is an error code, never a crash. */
    CHECK(ht_feed_key(NULL, 'a', &a) == HT_ERR_NULL && a.kind == HT_ACTION_PASS_THROUGH);
    CHECK(ht_feed_key(e, 0xD800, &a) == HT_ERR_BAD_CHAR);
    CHECK(ht_feed_key(e, 'a', NULL) == HT_ERR_NULL);
    CHECK(ht_reset(e, &a) == HT_OK);

    /* Learned words: load one, read it back. */
    HtLearnedWord w; memset(&w, 0, sizeof w);
    memcpy(w.word, "last", 4); w.word_len = 4; w.reading = HT_READING_VIETNAMESE;
    size_t loaded = 99;
    CHECK(ht_learned_load(e, &w, 1, &loaded) == HT_OK && loaded == 1);
    static HtLearnedWord list[HT_MAX_LEARNED];
    size_t n = 0;
    CHECK(ht_learned_get(e, list, HT_MAX_LEARNED, &n) == HT_OK && n == 1);
    CHECK(ht_learned_changed(e, list, 1, &n) == HT_ERR_BAD_LENGTH);

    ht_engine_free(e);
    ht_engine_free(NULL);
    puts("ok");
    return 0;
}
