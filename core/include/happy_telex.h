/*
 * Happy Telex core: C interface.  MIT license.
 *
 * Kept by hand; core/tests/ffi.rs checks that the constants match the Rust
 * side. Rules for callers:
 *  - Use one engine from one thread at a time (or add your own lock).
 *  - Every call returns HT_OK (0) or a negative error. On an error that has
 *    an action output, the output is set to pass-through: let the key through.
 *  - Nothing here allocates except ht_engine_new / ht_engine_free.
 *  - After HT_ERR_PANIC (a bug in the engine) call ht_reset.
 */
#ifndef HAPPY_TELEX_H
#define HAPPY_TELEX_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define HT_OK 0
#define HT_ERR_NULL (-1)        /* a required pointer was null */
#define HT_ERR_BAD_CHAR (-2)    /* not a valid Unicode scalar value */
#define HT_ERR_BAD_LENGTH (-3)  /* a length or capacity out of range */
#define HT_ERR_PANIC (-4)       /* engine bug caught; call ht_reset */

#define HT_ACTION_PASS_THROUGH 0       /* let the key through unchanged */
#define HT_ACTION_REPLACE 1            /* delete, type text, swallow the key */
#define HT_ACTION_REPLACE_THEN_PASS 2  /* delete, type text, then let the key through */

#define HT_READING_ENGLISH 0
#define HT_READING_VIETNAMESE 1

#define HT_MAX_ACTION_BYTES 128
#define HT_MAX_WORD_BYTES 32
#define HT_MAX_LEARNED 512
#define HT_MAX_NEAR_KEYS 8

typedef struct HtEngine HtEngine; /* opaque */

typedef struct HtAction {
    uint32_t kind;       /* HT_ACTION_* */
    uint32_t backspaces; /* characters to delete first */
    uint32_t text_len;   /* valid bytes in text */
    uint8_t text[HT_MAX_ACTION_BYTES]; /* UTF-8, not NUL-terminated */
} HtAction;

typedef struct HtLearnedWord {
    uint8_t word[HT_MAX_WORD_BYTES]; /* lowercase ASCII letters, not NUL-terminated */
    uint8_t word_len;
    uint8_t reading; /* HT_READING_* */
} HtLearnedWord;

/* Creates an engine with no learned words; NULL on failure. */
HtEngine *ht_engine_new(void);
/* Destroys an engine. NULL is allowed. */
void ht_engine_free(HtEngine *engine);

/* A letter or digit. code is a Unicode scalar value. out is always
 * pass-through unless ht_set_live is on: a word is corrected at its boundary
 * (D80). */
int32_t ht_feed_key(HtEngine *engine, uint32_t code, HtAction *out);
/* A boundary key: space, punctuation, Enter, Tab. */
int32_t ht_feed_boundary(HtEngine *engine, uint32_t code, HtAction *out);
/* The Delete (backspace) key. */
int32_t ht_feed_delete(HtEngine *engine, HtAction *out);
/* Click, arrow, shortcut, paste, focus or app change (SPEC section 6, rule 1).
 * Keeps learned words. out is always pass-through. */
int32_t ht_reset(HtEngine *engine, HtAction *out);

/* Touch keyboards only: on != 0 shows Vietnamese inside a word (D82). Off at
 * the start. Forgets the current word. */
int32_t ht_set_live(HtEngine *engine, int32_t on);

/* Touch keyboards only: which key a tap near a key's edge means (D74).
 * keys[0] is the key under the finger, the others are just across the edge,
 * nearest first; count is 1 to HT_MAX_NEAR_KEYS. *chosen gets an index into
 * keys, 0 on every error. Types nothing: feed the chosen key afterwards. */
int32_t ht_choose_key(const HtEngine *engine, const uint32_t *keys,
                      size_t count, size_t *chosen);

/* Replaces the learned words with the saved list. count <= HT_MAX_LEARNED.
 * Invalid entries are skipped. loaded (may be NULL) gets the number kept. */
int32_t ht_learned_load(HtEngine *engine, const HtLearnedWord *words,
                        size_t count, size_t *loaded);
/* Call after each event. Returns 1 and copies the whole list into out (room
 * for capacity >= HT_MAX_LEARNED entries; *count set) once after learning
 * changed it, so the shell can save it. Returns 0 if nothing changed, or a
 * negative error. */
int32_t ht_learned_changed(HtEngine *engine, HtLearnedWord *out,
                           size_t capacity, size_t *count);
/* Copies the whole learned list (same argument rules). Returns 0 on success. */
int32_t ht_learned_get(HtEngine *engine, HtLearnedWord *out,
                       size_t capacity, size_t *count);

#ifdef __cplusplus
}
#endif

#endif /* HAPPY_TELEX_H */
