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
    let text = "Tooi cos meeting car ngayf, nhwng ddi last with you car. \
                neeus muoons reset ddieenj thoaij max@gmail.com file.docx \
                VIEETJ test1 ass off ddc nguwoif Jeff Wilson ";
    let keys: Vec<char> = text.chars().collect();
    let mut e = Engine::new();
    let before = COUNT.with(Cell::get);
    for (i, &c) in keys.iter().enumerate() {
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
    for c in "bus \u{8}bus \u{8}bus last \u{8}\u{8}".chars() {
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
