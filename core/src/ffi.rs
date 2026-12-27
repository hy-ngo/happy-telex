//! C interface (SPEC section 7, DECISIONS D17, D33).
//!
//! A thin layer over [`Engine`] for the platform shells. Rules:
//! - No allocation on the typing path: results go into a struct the caller
//!   provides. Only `ht_engine_new` and `ht_engine_free` allocate.
//! - No panic crosses the boundary: every call is wrapped in `catch_unwind`
//!   and returns [`HT_ERR_PANIC`] instead. Null pointers, bad lengths and
//!   invalid characters return an error code. On any error an action
//!   output is set to pass-through, so the key is never lost.
//! - Typed text is never logged.
//!
//! The header is `core/include/happy_telex.h` (kept by hand; a test checks
//! that its constants match this file).

use crate::{Action, Engine, LearnedWord, Reading, MAX_ACTION_BYTES, MAX_LEARNED};
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Success.
pub const HT_OK: i32 = 0;
/// A required pointer was null.
pub const HT_ERR_NULL: i32 = -1;
/// A number was not a valid Unicode character.
pub const HT_ERR_BAD_CHAR: i32 = -2;
/// A length or capacity was out of range.
pub const HT_ERR_BAD_LENGTH: i32 = -3;
/// The engine panicked (a bug). The call had no effect the shell can rely on;
/// call `ht_reset`.
pub const HT_ERR_PANIC: i32 = -4;

/// Action kinds.
pub const HT_ACTION_PASS_THROUGH: u32 = 0;
pub const HT_ACTION_REPLACE: u32 = 1;
pub const HT_ACTION_REPLACE_THEN_PASS: u32 = 2;

/// Reading values for learned words.
pub const HT_READING_ENGLISH: u8 = 0;
pub const HT_READING_VIETNAMESE: u8 = 1;

/// Longest learned word in bytes.
pub const HT_MAX_WORD_BYTES: usize = crate::english::MAX_WORD_LEN;

/// Most keys one `ht_choose_key` call takes.
pub const HT_MAX_NEAR_KEYS: usize = 8;

/// Opaque engine handle.
pub struct HtEngine(Engine);

/// What the shell must do for one event. Filled in by the call.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HtAction {
    /// `HT_ACTION_*`.
    pub kind: u32,
    /// Characters to delete first.
    pub backspaces: u32,
    /// Number of valid bytes in `text`.
    pub text_len: u32,
    /// UTF-8 replacement text, not NUL-terminated.
    pub text: [u8; MAX_ACTION_BYTES],
}

/// One learned word.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HtLearnedWord {
    /// Lowercase ASCII letters, not NUL-terminated.
    pub word: [u8; HT_MAX_WORD_BYTES],
    /// Number of valid bytes in `word`.
    pub word_len: u8,
    /// `HT_READING_*`.
    pub reading: u8,
}

const EMPTY_ACTION: HtAction = HtAction {
    kind: HT_ACTION_PASS_THROUGH,
    backspaces: 0,
    text_len: 0,
    text: [0; MAX_ACTION_BYTES],
};

const EMPTY_WORD: HtLearnedWord = HtLearnedWord {
    word: [0; HT_MAX_WORD_BYTES],
    word_len: 0,
    reading: HT_READING_ENGLISH,
};

fn guard<F: FnOnce() -> i32>(f: F) -> i32 {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(HT_ERR_PANIC)
}

fn write_action(out: &mut HtAction, action: Action) {
    let (kind, backspaces, text) = match action {
        Action::PassThrough => (HT_ACTION_PASS_THROUGH, 0, None),
        Action::Replace { backspaces, text } => (HT_ACTION_REPLACE, backspaces, Some(text)),
        Action::ReplaceThenPass { backspaces, text } => {
            (HT_ACTION_REPLACE_THEN_PASS, backspaces, Some(text))
        }
    };
    *out = EMPTY_ACTION;
    out.kind = kind;
    out.backspaces = u32::try_from(backspaces).unwrap_or(u32::MAX);
    if let Some(t) = text {
        let b = t.as_str().as_bytes();
        out.text[..b.len()].copy_from_slice(b);
        out.text_len = b.len() as u32;
    }
}

/// Runs an event that returns an action. `out` is set to pass-through first
/// so that every error leaves a safe value.
///
/// # Safety
/// `engine` and `out` must each be null or valid for the access made.
unsafe fn event<F: FnOnce(&mut Engine) -> Action>(
    engine: *mut HtEngine,
    out: *mut HtAction,
    f: F,
) -> i32 {
    // SAFETY: caller guarantees `out` is null or valid for writes.
    let Some(out) = (unsafe { out.as_mut() }) else {
        return HT_ERR_NULL;
    };
    *out = EMPTY_ACTION;
    // SAFETY: caller guarantees `engine` is null or a live handle from
    // `ht_engine_new` that no other thread is using.
    let Some(engine) = (unsafe { engine.as_mut() }) else {
        return HT_ERR_NULL;
    };
    guard(|| {
        let action = f(&mut engine.0);
        write_action(out, action);
        HT_OK
    })
}

/// Creates an engine with no learned words. Returns null if it could not be
/// created. Free it with [`ht_engine_free`].
#[no_mangle]
pub extern "C" fn ht_engine_new() -> *mut HtEngine {
    catch_unwind(|| Box::into_raw(Box::new(HtEngine(Engine::new()))))
        .unwrap_or(std::ptr::null_mut())
}

/// Destroys an engine. Null is allowed and does nothing.
///
/// # Safety
/// `engine` must be null or a pointer from [`ht_engine_new`] not yet freed.
#[no_mangle]
pub unsafe extern "C" fn ht_engine_free(engine: *mut HtEngine) {
    if !engine.is_null() {
        // SAFETY: non-null, and by contract it came from `Box::into_raw` in
        // `ht_engine_new` and is freed once.
        let _ = catch_unwind(AssertUnwindSafe(|| drop(unsafe { Box::from_raw(engine) })));
    }
}

/// A letter or digit was typed. `code` is a Unicode scalar value.
///
/// # Safety
/// `engine` and `out` must be null or valid; see the header.
#[no_mangle]
pub unsafe extern "C" fn ht_feed_key(engine: *mut HtEngine, code: u32, out: *mut HtAction) -> i32 {
    let Some(c) = char::from_u32(code) else {
        // SAFETY: `out` is null or valid for writes (contract).
        if let Some(o) = unsafe { out.as_mut() } {
            *o = EMPTY_ACTION;
        }
        return HT_ERR_BAD_CHAR;
    };
    // SAFETY: forwarded contract.
    unsafe { event(engine, out, |e| e.feed_key(c)) }
}

/// A boundary key (space, punctuation, Enter, Tab) was typed.
///
/// # Safety
/// `engine` and `out` must be null or valid; see the header.
#[no_mangle]
pub unsafe extern "C" fn ht_feed_boundary(
    engine: *mut HtEngine,
    code: u32,
    out: *mut HtAction,
) -> i32 {
    let Some(c) = char::from_u32(code) else {
        // SAFETY: `out` is null or valid for writes (contract).
        if let Some(o) = unsafe { out.as_mut() } {
            *o = EMPTY_ACTION;
        }
        return HT_ERR_BAD_CHAR;
    };
    // SAFETY: forwarded contract.
    unsafe { event(engine, out, |e| e.feed_boundary(c)) }
}

/// The Delete (backspace) key was typed.
///
/// # Safety
/// `engine` and `out` must be null or valid; see the header.
#[no_mangle]
pub unsafe extern "C" fn ht_feed_delete(engine: *mut HtEngine, out: *mut HtAction) -> i32 {
    // SAFETY: forwarded contract.
    unsafe { event(engine, out, Engine::feed_delete) }
}

/// Forget the word and sentence context (click, arrow, shortcut, paste, focus
/// or app change). Learned words are kept. `out` is always pass-through.
///
/// # Safety
/// `engine` and `out` must be null or valid; see the header.
#[no_mangle]
pub unsafe extern "C" fn ht_reset(engine: *mut HtEngine, out: *mut HtAction) -> i32 {
    // SAFETY: forwarded contract.
    unsafe { event(engine, out, Engine::reset) }
}

/// Touch keyboards: `on` non-zero shows Vietnamese inside a word (D82); zero,
/// the start value, shows the raw keys (D80). Forgets the current word.
///
/// # Safety
/// `engine` must be null or valid; see the header.
#[no_mangle]
pub unsafe extern "C" fn ht_set_live(engine: *mut HtEngine, on: i32) -> i32 {
    // SAFETY: `engine` is null or a live handle (contract).
    let Some(engine) = (unsafe { engine.as_mut() }) else {
        return HT_ERR_NULL;
    };
    guard(|| {
        engine.0.set_live(on != 0);
        HT_OK
    })
}

/// Which key a tap near a key's edge means (D74). `keys[0]` is the key under
/// the finger, the others are just across the edge, nearest first. `chosen`
/// receives an index into `keys`, 0 on every error. Types nothing: feed the
/// chosen key with [`ht_feed_key`]. `count` is 1 to [`HT_MAX_NEAR_KEYS`].
///
/// # Safety
/// `keys` must be null or point to `count` readable values. `engine` and
/// `chosen` must be null or valid; see the header.
#[no_mangle]
pub unsafe extern "C" fn ht_choose_key(
    engine: *const HtEngine,
    keys: *const u32,
    count: usize,
    chosen: *mut usize,
) -> i32 {
    // SAFETY: `chosen` is null or valid for writes (contract).
    let Some(chosen) = (unsafe { chosen.as_mut() }) else {
        return HT_ERR_NULL;
    };
    *chosen = 0;
    // SAFETY: `engine` is null or a live handle (contract).
    let Some(engine) = (unsafe { engine.as_ref() }) else {
        return HT_ERR_NULL;
    };
    if keys.is_null() {
        return HT_ERR_NULL;
    }
    if count == 0 || count > HT_MAX_NEAR_KEYS {
        return HT_ERR_BAD_LENGTH;
    }
    // SAFETY: non-null, and the caller guarantees `count` readable values.
    let input = unsafe { std::slice::from_raw_parts(keys, count) };
    let mut buf = ['\0'; HT_MAX_NEAR_KEYS];
    for (d, &code) in buf.iter_mut().zip(input) {
        let Some(c) = char::from_u32(code) else {
            return HT_ERR_BAD_CHAR;
        };
        *d = c;
    }
    guard(|| {
        *chosen = engine.0.choose_key(&buf[..count]);
        HT_OK
    })
}

fn to_c(w: &LearnedWord) -> HtLearnedWord {
    let mut c = EMPTY_WORD;
    let b = w.word().as_bytes();
    let n = b.len().min(HT_MAX_WORD_BYTES);
    c.word[..n].copy_from_slice(&b[..n]);
    c.word_len = n as u8;
    c.reading = match w.reading() {
        Reading::English => HT_READING_ENGLISH,
        Reading::Vietnamese => HT_READING_VIETNAMESE,
    };
    c
}

fn from_c(w: &HtLearnedWord) -> Option<LearnedWord> {
    let n = usize::from(w.word_len);
    if n == 0 || n > HT_MAX_WORD_BYTES {
        return None;
    }
    let word = std::str::from_utf8(&w.word[..n]).ok()?;
    let reading = match w.reading {
        HT_READING_ENGLISH => Reading::English,
        HT_READING_VIETNAMESE => Reading::Vietnamese,
        _ => return None,
    };
    LearnedWord::new(word, reading)
}

/// Replaces the learned words (for example with the saved list). `count` must
/// be at most `HT_MAX_LEARNED`. Invalid entries are skipped by the engine.
/// If `loaded` is not null it receives how many words are now learned.
///
/// # Safety
/// `words` must point to `count` readable entries (or be null when `count`
/// is 0). `engine` and `loaded` must be null or valid.
#[no_mangle]
pub unsafe extern "C" fn ht_learned_load(
    engine: *mut HtEngine,
    words: *const HtLearnedWord,
    count: usize,
    loaded: *mut usize,
) -> i32 {
    // SAFETY: `loaded` is null or valid for writes (contract).
    if let Some(l) = unsafe { loaded.as_mut() } {
        *l = 0;
    }
    // SAFETY: `engine` is null or a live handle (contract).
    let Some(engine) = (unsafe { engine.as_mut() }) else {
        return HT_ERR_NULL;
    };
    if count > MAX_LEARNED {
        return HT_ERR_BAD_LENGTH;
    }
    let input: &[HtLearnedWord] = if count == 0 {
        &[]
    } else if words.is_null() {
        return HT_ERR_NULL;
    } else {
        // SAFETY: non-null, and the caller guarantees `count` readable entries.
        unsafe { std::slice::from_raw_parts(words, count) }
    };
    guard(|| {
        let Some(filler) = LearnedWord::new("a", Reading::English) else {
            return HT_ERR_BAD_LENGTH;
        };
        // Fixed stack buffer (about 20 KB): loading is not on the typing path
        // but still avoids the heap.
        let mut buf = [filler; MAX_LEARNED];
        let mut n = 0;
        for w in input {
            if let Some(w) = from_c(w) {
                buf[n] = w;
                n += 1;
            }
        }
        let kept = engine.0.load_learned(&buf[..n]);
        // SAFETY: `loaded` is null or valid for writes (contract).
        if let Some(l) = unsafe { loaded.as_mut() } {
            *l = kept;
        }
        HT_OK
    })
}

fn copy_list(list: &[LearnedWord], out: *mut HtLearnedWord, count: *mut usize) {
    for (i, w) in list.iter().enumerate() {
        // SAFETY: the caller checked `capacity >= MAX_LEARNED >= list.len()`
        // and that `out` has room for that many entries (contract).
        unsafe { out.add(i).write(to_c(w)) };
    }
    // SAFETY: `count` was checked non-null by the caller.
    unsafe { *count = list.len() };
}

/// Checks the output arguments of the two list calls.
fn list_args(out: *mut HtLearnedWord, capacity: usize, count: *mut usize) -> i32 {
    if out.is_null() || count.is_null() {
        return HT_ERR_NULL;
    }
    // SAFETY: `count` is non-null and valid for writes (contract).
    unsafe { *count = 0 };
    if capacity < MAX_LEARNED {
        return HT_ERR_BAD_LENGTH;
    }
    HT_OK
}

/// Asks whether learning changed the list. Call after each event. Returns 1
/// and copies the whole list into `out` (setting `*count`) once after a
/// change, 0 if nothing changed (`*count` is 0), or a negative error. `capacity`
/// must be at least `HT_MAX_LEARNED`; a smaller one is an error and the change
/// stays pending. Save the list when you get 1. The list may be empty.
///
/// # Safety
/// `out` must have room for `capacity` entries; `engine` and `count` must be
/// valid.
#[no_mangle]
pub unsafe extern "C" fn ht_learned_changed(
    engine: *mut HtEngine,
    out: *mut HtLearnedWord,
    capacity: usize,
    count: *mut usize,
) -> i32 {
    let rc = list_args(out, capacity, count);
    if rc != HT_OK {
        return rc;
    }
    // SAFETY: `engine` is null or a live handle (contract).
    let Some(engine) = (unsafe { engine.as_mut() }) else {
        return HT_ERR_NULL;
    };
    guard(|| match engine.0.learned_changed() {
        Some(list) => {
            copy_list(list, out, count);
            1
        }
        None => HT_OK,
    })
}

/// Copies the whole learned list into `out` (for a menu or a save on quit).
/// Same argument rules as [`ht_learned_changed`]; returns 0 on success.
///
/// # Safety
/// `out` must have room for `capacity` entries; `engine` and `count` must be
/// valid.
#[no_mangle]
pub unsafe extern "C" fn ht_learned_get(
    engine: *mut HtEngine,
    out: *mut HtLearnedWord,
    capacity: usize,
    count: *mut usize,
) -> i32 {
    let rc = list_args(out, capacity, count);
    if rc != HT_OK {
        return rc;
    }
    // SAFETY: `engine` is null or a live handle (contract).
    let Some(engine) = (unsafe { engine.as_mut() }) else {
        return HT_ERR_NULL;
    };
    guard(|| {
        copy_list(engine.0.learned(), out, count);
        HT_OK
    })
}
