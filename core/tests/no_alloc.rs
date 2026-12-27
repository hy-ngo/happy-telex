//! The typing path must not allocate (CLAUDE.md rule 1, SPEC section 7).
//! A counting allocator records allocations made on this test's thread while
//! keys, boundaries, deletes and resets are fed to the engine.

use happy_telex_core::Engine;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;

thread_local! {
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        COUNT.with(|c| c.set(c.get() + 1));
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static A: Counting = Counting;

#[test]
fn typing_path_does_not_allocate() {
    no_allocation(false);
}

#[test]
fn typing_path_on_a_phone_does_not_allocate() {
    no_allocation(true);
}

fn no_allocation(live: bool) {
    let text = "Tooi cos meeting car ngayf, nhwng ddi last with you car. \
                neeus muoons reset ddieenj thoaij max@gmail.com file.docx \
                VIEETJ test1 ass off ddc nguwoif Jeff Wilson ";
    let keys: Vec<char> = text.chars().collect();
    let mut e = Engine::new();
    e.set_live(live);
    let before = COUNT.with(Cell::get);
    for (i, &c) in keys.iter().enumerate() {
        let _ = e.choose_key(&[c, 'x', 'u']);
        let _ = if c.is_alphanumeric() {
            e.feed_key(c)
        } else {
            e.feed_boundary(c)
        };
        if i % 7 == 3 {
            let _ = e.feed_delete();
        }
        if i % 53 == 0 {
            let _ = e.reset();
        }
    }
    // Delete toggles and learning: `bus` is learned on the second toggle.
    // Then repeated toggles with Space and Delete (D38), which undo and
    // redo that learning.
    for c in
        "bus \u{8}bus \u{8}bus last \u{8}\u{8} \u{8}\u{8} \u{8}. bus \u{8}\u{8} \u{8}\u{8} \u{8}"
            .chars()
    {
        let _ = match c {
            '\u{8}' => e.feed_delete(),
            c if c.is_alphanumeric() => e.feed_key(c),
            c => e.feed_boundary(c),
        };
        let _ = e.learned_changed();
    }
    let after = COUNT.with(Cell::get);
    assert_eq!(after, before, "the engine allocated on the typing path");
    assert_eq!(e.learned().len(), 1);
}

/// The same, through the C interface: events, errors, and the learned-list
/// calls (the output buffer is made before counting starts).
#[test]
fn ffi_typing_path_does_not_allocate() {
    use happy_telex_core::ffi::*;
    use happy_telex_core::MAX_LEARNED;

    let e = ht_engine_new();
    let mut a = HtAction {
        kind: 0,
        backspaces: 0,
        text_len: 0,
        text: [0; happy_telex_core::MAX_ACTION_BYTES],
    };
    let blank = HtLearnedWord {
        word: [0; HT_MAX_WORD_BYTES],
        word_len: 0,
        reading: 0,
    };
    let mut list = vec![blank; MAX_LEARNED];
    let mut n = 0usize;
    let text = "tooi cos meeting car ngayf neeus reset max@gmail.com bus \u{8}bus \u{8}bus last ";
    let before = COUNT.with(Cell::get);
    for c in text.chars() {
        // SAFETY: `e` is live; `a`, `list` and `n` are valid outputs.
        unsafe {
            match c {
                '\u{8}' => ht_feed_delete(e, &mut a),
                c if c.is_alphanumeric() => ht_feed_key(e, c as u32, &mut a),
                c => ht_feed_boundary(e, c as u32, &mut a),
            };
            ht_learned_changed(e, list.as_mut_ptr(), MAX_LEARNED, &mut n);
            ht_learned_get(e, list.as_mut_ptr(), MAX_LEARNED, &mut n);
            ht_reset(e, &mut a);
            let mut chosen = 0usize;
            ht_choose_key(e, [c as u32, 'u' as u32].as_ptr(), 2, &mut chosen);
            // Error paths too.
            ht_choose_key(e, [0xD800u32].as_ptr(), 1, &mut chosen);
            ht_feed_key(e, 0xD800, &mut a);
            ht_feed_key(std::ptr::null_mut(), 'a' as u32, &mut a);
            ht_learned_load(e, list.as_ptr(), 0, &mut n);
        }
    }
    let after = COUNT.with(Cell::get);
    // SAFETY: freed once.
    unsafe { ht_engine_free(e) };
    assert_eq!(
        after, before,
        "the C interface allocated on the typing path"
    );
}
