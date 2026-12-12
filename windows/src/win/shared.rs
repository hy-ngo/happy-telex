//! What the threads share. Locks are held only for a copy or a lookup, so
//! the hook thread never waits for the menu.

use happy_telex_core::LearnedWord;
use happy_telex_windows::logic::excluded::ExcludedApps;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_APP};

/// An app the user was in.
#[derive(Clone, Debug)]
pub struct App {
    /// Program file name, for example `Zalo.exe`.
    pub program: String,
    /// Full path, only to read the display name for the menu; never saved.
    pub path: String,
}

/// Something the menu asks the hook thread to do.
pub enum Command {
    /// Settings changed: read them again and forget the current word.
    Refresh,
    /// Put the hooks back (after sleep or unlocking).
    ReinstallHooks,
    ForgetLearned(String),
    ClearLearned,
}

#[derive(Default)]
pub struct Shared {
    pub turned_off: AtomicBool,
    /// Another Vietnamese typing program is running.
    pub other_program: AtomicBool,
    /// Windows' own Vietnamese input method is the active one.
    pub vietnamese_method: AtomicBool,
    pub excluded: Mutex<ExcludedApps>,
    pub learned: Mutex<Vec<LearnedWord>>,
    pub last_app: Mutex<Option<App>>,
    commands: Mutex<Vec<Command>>,
    pub hook_thread: AtomicU32,
}

pub static SHARED: LazyLock<Shared> = LazyLock::new(Shared::default);

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Wakes the hook thread to run its commands.
pub const WM_COMMANDS: u32 = WM_APP + 1;

impl Shared {
    pub fn send(&self, command: Command) {
        lock(&self.commands).push(command);
        // SAFETY: posting to a thread id that is gone only fails.
        unsafe {
            let _ = PostThreadMessageW(
                self.hook_thread.load(Ordering::SeqCst),
                WM_COMMANDS,
                WPARAM(0),
                LPARAM(0),
            );
        }
    }

    pub fn take_commands(&self) -> Vec<Command> {
        std::mem::take(&mut *lock(&self.commands))
    }
}
