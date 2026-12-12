//! The hook thread: both hooks, the typing session and the safety rules of
//! SPEC 6. Nothing here logs or stores what is typed.

use super::field::FieldClient;
use super::front::{self, Front};
use super::send::{self, PressedKey, MARKER};
use super::shared::{lock, Command, SHARED, WM_COMMANDS};
use super::{files, keyboard};
use happy_telex_windows::logic::focus::{FocusChange, FocusTracker, Reported};
use happy_telex_windows::logic::key_map::{classify, KeyInput};
use happy_telex_windows::logic::session::{Outcome, Session};
use happy_telex_windows::logic::{apps, autocomplete, learned, timing};
use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicU32, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::{
    GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_HIGHEST,
};
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardLayout, GetLastInputInfo, HKL, LASTINPUTINFO,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetGUIThreadInfo, GetMessageW,
    GetWindowLongPtrW, GetWindowThreadProcessId, KillTimer, SetTimer, SetWindowsHookExW,
    UnhookWindowsHookEx, EVENT_OBJECT_FOCUS, EVENT_SYSTEM_FOREGROUND, GUITHREADINFO,
    GUI_INMENUMODE, GUI_POPUPMENUMODE, GUI_SYSTEMMENUMODE, GWL_STYLE, HC_ACTION, HHOOK,
    KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED, MSG, WH_KEYBOARD_LL, WH_MOUSE_LL,
    WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MBUTTONDOWN,
    WM_RBUTTONDOWN, WM_SYSKEYDOWN, WM_TIMER, WM_XBUTTONDOWN,
};

/// Keys the e2e program sends count as typed by a person (CI only).
#[cfg(feature = "test-input")]
const TEST_MARKER: usize = 0x4854_5445; // "HTTE"

const ES_PASSWORD: isize = 0x20;

/// Why a word was dropped, for the e2e log. Never what was typed, and not in
/// the build users get.
macro_rules! trace {
    ($($arg:tt)*) => {
        #[cfg(feature = "test-input")]
        eprintln!("NOTE  {} {}", now(), format_args!($($arg)*));
    };
}

/// Tick count when a hook was last called (rule 6).
static LAST_CALL: AtomicU32 = AtomicU32::new(0);

struct Hook {
    session: Session,
    field: FieldClient,
    focus: FocusTracker,
    /// Whether the field focus just left was a password field.
    left_password: bool,
    /// Letters typed since focus left it.
    unsure_letters: bool,
    window: HWND,
    front: Front,
    /// The app in front is excluded, out of reach, or happyTelex itself.
    front_passive: bool,
    /// The window with the keyboard inside the app, and whether it is a
    /// classic Windows text box (whose style says if it hides a password).
    focus_window: HWND,
    is_edit: bool,
    layout: HKL,
    vietnamese_method: bool,
    layout_supported: bool,
    last_boundary: Option<PressedKey>,
    keyboard_hook: HHOOK,
    mouse_hook: HHOOK,
    watchdog: usize,
    recheck: usize,
}

thread_local! {
    static HOOK: RefCell<Option<Hook>> = const { RefCell::new(None) };
}

/// Runs `f` on the hook state. Does nothing if it is in use, which only
/// happens when Windows calls back while a key is being handled.
fn with_hook<R>(f: impl FnOnce(&mut Hook) -> R) -> Option<R> {
    HOOK.with(|h| h.try_borrow_mut().ok().and_then(|mut h| h.as_mut().map(f)))
}

fn now() -> u32 {
    // SAFETY: no preconditions.
    unsafe { GetTickCount() }
}

/// Starts the thread. `ready` gets false when Windows refuses the hook.
pub fn start(session: Session, ready: std::sync::mpsc::Sender<bool>) {
    std::thread::spawn(move || run(session, ready));
}

fn run(session: Session, ready: std::sync::mpsc::Sender<bool>) {
    // SAFETY: plain calls; the callbacks below match the types Windows
    // expects and stay valid for the life of the program.
    unsafe {
        SHARED
            .hook_thread
            .store(GetCurrentThreadId(), Ordering::SeqCst);
        // Windows passes a key on without us if we are late.
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        LAST_CALL.store(now(), Ordering::SeqCst);

        let window = GetForegroundWindow();
        let mut hook = Hook {
            session,
            field: FieldClient::start(),
            focus: FocusTracker::default(),
            left_password: false,
            unsure_letters: false,
            window,
            front: front::describe(window),
            front_passive: true,
            focus_window: HWND::default(),
            is_edit: false,
            layout: HKL::default(),
            vietnamese_method: false,
            layout_supported: false,
            last_boundary: None,
            keyboard_hook: HHOOK::default(),
            mouse_hook: HHOOK::default(),
            watchdog: SetTimer(None, 0, 3000, None),
            recheck: 0,
        };
        hook.app_switched(window);
        let installed = hook.install();
        HOOK.with(|h| *h.borrow_mut() = Some(hook));
        let _ = ready.send(installed);
        if !installed {
            return;
        }
        for event in [EVENT_SYSTEM_FOREGROUND, EVENT_OBJECT_FOCUS] {
            SetWinEventHook(
                event,
                event,
                None,
                Some(window_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            );
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            match msg.message {
                WM_TIMER => {
                    with_hook(|h| h.timer(msg.wParam.0));
                }
                WM_COMMANDS => {
                    with_hook(Hook::run_commands);
                }
                _ => {
                    DispatchMessageW(&msg);
                }
            }
        }
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    LAST_CALL.store(now(), Ordering::SeqCst);
    if code == HC_ACTION as i32 && matches!(wparam.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
        // SAFETY: for HC_ACTION, Windows passes a valid structure.
        let key = unsafe { *(lparam.0 as *const KBDLLHOOKSTRUCT) };
        // Our own keys first: Windows calls back here while we send them.
        if key.dwExtraInfo != MARKER {
            let swallow = catch_unwind(AssertUnwindSafe(|| with_hook(|h| h.key_down(&key))));
            if let Ok(Some(true)) = swallow {
                return LRESULT(1);
            }
        }
    }
    // SAFETY: passes on what Windows gave us.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    LAST_CALL.store(now(), Ordering::SeqCst);
    if code == HC_ACTION as i32
        && matches!(
            wparam.0 as u32,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
        )
    {
        with_hook(|h| {
            h.session.reset(); // Rule 1: click.
            h.recheck_field();
        });
    }
    // SAFETY: passes on what Windows gave us.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn window_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    child: i32,
    _thread: u32,
    _time: u32,
) {
    with_hook(|h| {
        // SAFETY: no preconditions.
        let front = unsafe { GetForegroundWindow() };
        if front != h.window {
            h.app_switched(front);
        }
        if event == EVENT_OBJECT_FOCUS {
            let mut process = 0;
            // SAFETY: `process` outlives the call.
            unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
            // Rule 1. Reports from apps in the background do not matter.
            if process == h.front.process {
                h.focus_reported((window.0 as isize, object, child));
            }
        }
    });
}

impl Hook {
    /// Installs both hooks, replacing any that are there.
    fn install(&mut self) -> bool {
        // SAFETY: the callbacks have the right type; old handles are removed
        // once. A handle Windows already removed only makes this fail.
        unsafe {
            for old in [self.keyboard_hook, self.mouse_hook] {
                if !old.is_invalid() {
                    let _ = UnhookWindowsHookEx(old);
                }
            }
            let module = GetModuleHandleW(None).ok().map(Into::into);
            self.keyboard_hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), module, 0)
                .unwrap_or_default();
            self.mouse_hook =
                SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), module, 0).unwrap_or_default();
        }
        LAST_CALL.store(now(), Ordering::SeqCst);
        !self.keyboard_hook.is_invalid()
    }

    fn timer(&mut self, id: usize) {
        if id == self.recheck {
            // SAFETY: our own timer.
            unsafe {
                let _ = KillTimer(None, id);
            }
            self.recheck = 0;
            self.field.check_again();
        } else if id == self.watchdog {
            let mut info = LASTINPUTINFO {
                cbSize: size_of::<LASTINPUTINFO>() as u32,
                dwTime: 0,
            };
            // SAFETY: the structure has its size filled in.
            let ok = unsafe { GetLastInputInfo(&mut info) }.as_bool();
            // Rule 6: Windows drops a slow hook without telling.
            if ok && timing::hook_lost(info.dwTime, LAST_CALL.load(Ordering::SeqCst), now()) {
                self.session.reset();
                self.install();
            }
        }
    }

    fn run_commands(&mut self) {
        for command in SHARED.take_commands() {
            match command {
                Command::Refresh => {}
                Command::ReinstallHooks => {
                    self.install();
                }
                Command::ForgetLearned(word) => {
                    self.session.forget_learned(&word);
                    self.save_learned();
                }
                Command::ClearLearned => {
                    self.session.clear_learned();
                    self.save_learned();
                }
            }
        }
        self.app_switched(self.window);
    }

    fn save_learned(&self) {
        let list = self.session.learned().to_vec();
        files::save(files::LEARNED, learned::encode(&list));
        *lock(&SHARED.learned) = list;
    }

    /// Rule 1: another app came to the front. Also decides rules 4 and 5
    /// for it.
    fn app_switched(&mut self, window: HWND) {
        trace!("app in front: {window:?}");
        self.window = window;
        self.front = front::describe(window);
        let f = &self.front;
        self.front_passive = f.is_self
            || f.out_of_reach
            || f.app.program.is_empty()
            || lock(&SHARED.excluded).contains(&f.app.program);
        self.field.may_suggest = autocomplete::may_suggest(&f.app.program);
        if !f.is_self
            && !f.app.program.is_empty()
            && !apps::is_shell_window(&f.class, &f.app.program)
        {
            *lock(&SHARED.last_app) = Some(f.app.clone());
        }
        self.focus.forget();
        self.focus_window = HWND::default();
        self.field_changed();
    }

    /// Rule 1: an app says which element has focus.
    fn focus_reported(&mut self, element: Reported) {
        let was_away = self.focus.is_away();
        let change = self.focus.report(element, now(), self.field.may_suggest);
        trace!("focus report {element:?}: {change:?}");
        match change {
            FocusChange::Same => {}
            FocusChange::Moved => {
                let partly_seen = self.unsure_letters;
                self.field_changed();
                if partly_seen {
                    self.session.passed_by(KeyInput::Key('a'));
                }
            }
            FocusChange::Left | FocusChange::Back => {
                if change == FocusChange::Back {
                    self.unsure_letters = false;
                } else if !was_away {
                    self.unsure_letters = false;
                    self.left_password = self.field.is_password();
                }
                // Ask about the new field now, so the answer is there when
                // the user starts typing.
                if !self.front_passive {
                    self.field.focus_unsure(self.left_password);
                }
            }
        }
    }

    /// Rule 1: focus moved. Rule 3: ask whether it is a password field.
    fn field_changed(&mut self) {
        self.session.reset();
        self.last_boundary = None;
        self.unsure_letters = false;
        if !self.front_passive {
            self.field.focus_moved();
        }
    }

    /// Focus may move in a moment (click, Tab, Enter): ask again then.
    fn recheck_field(&mut self) {
        if self.recheck == 0 && !self.front_passive {
            // SAFETY: a timer for this thread, removed when it fires.
            self.recheck = unsafe { SetTimer(None, 0, 60, None) };
        }
    }

    /// Refreshes what can change between two keys. True when a menu is open:
    /// letters are then menu shortcuts.
    fn look_at_window(&mut self) -> bool {
        // SAFETY: the structure has its size filled in; plain queries.
        unsafe {
            let window = GetForegroundWindow();
            if window != self.window {
                self.app_switched(window);
            }
            let mut info = GUITHREADINFO {
                cbSize: size_of::<GUITHREADINFO>() as u32,
                ..Default::default()
            };
            let ok = GetGUIThreadInfo(self.front.thread, &mut info).is_ok();
            let focus = if ok { info.hwndFocus } else { HWND::default() };
            if focus != self.focus_window {
                let first = self.focus_window.is_invalid();
                self.focus_window = focus;
                let class = front::class_name(focus).to_ascii_lowercase();
                self.is_edit = class.contains("edit");
                // The first look after an app switch is not a move.
                if !first {
                    trace!("focus window is now {focus:?}");
                    self.field_changed();
                }
            }
            let thread = match GetWindowThreadProcessId(focus, None) {
                0 => self.front.thread,
                t => t,
            };
            let layout = GetKeyboardLayout(thread);
            let method = SHARED.vietnamese_method.load(Ordering::Relaxed);
            if layout != self.layout || method != self.vietnamese_method {
                self.layout = layout;
                self.vietnamese_method = method;
                self.layout_supported = keyboard::is_supported(layout, method);
                self.session.reset();
            }
            ok && (info.flags & (GUI_INMENUMODE | GUI_POPUPMENUMODE | GUI_SYSTEMMENUMODE)).0 != 0
        }
    }

    /// Rules 3 to 5 and the on/off switch (D51): every key passes untouched.
    fn passive(&self) -> bool {
        // SAFETY: a query; a window that is gone gives 0.
        let hides = self.is_edit
            && unsafe { GetWindowLongPtrW(self.focus_window, GWL_STYLE) } & ES_PASSWORD != 0;
        SHARED.turned_off.load(Ordering::Relaxed)
            || SHARED.other_program.load(Ordering::Relaxed)
            || self.front_passive
            || !self.layout_supported
            || hides
            || self.field.is_password()
    }

    /// A key-down. True to swallow it.
    fn key_down(&mut self, key: &KBDLLHOOKSTRUCT) -> bool {
        let injected = key.flags.contains(LLKHF_INJECTED);
        #[cfg(feature = "test-input")]
        let injected = injected && key.dwExtraInfo != TEST_MARKER;
        if injected {
            // Another program is typing (password manager, AutoHotkey).
            self.session.reset();
            return false;
        }
        let menu_open = self.look_at_window();
        let mods = keyboard::modifiers();
        let vk = key.vkCode as u16;
        let typed = keyboard::typed(vk, key.scanCode as u16, mods.shift, self.layout);
        let input = classify(vk, mods, typed.char());

        // Edge moves focus to its suggestions and back while the first word
        // is typed in the address bar (D69). Elsewhere the first key after
        // focus left means a new field.
        let may_return = self.field.may_suggest
            && matches!(input, KeyInput::Key(_))
            && (self.session.in_word() || self.unsure_letters);
        if self.focus.gone(now(), may_return) {
            self.session.reset();
            if self.unsure_letters {
                // Part of this word went past, perhaps in the old field.
                self.session.passed_by(KeyInput::Key('a'));
            }
            self.unsure_letters = false;
            self.last_boundary = None;
            self.field.focus_gone();
        }

        if menu_open || self.passive() {
            trace!(
                "passive: menu {menu_open}, app {}, layout {}, password {}",
                self.front_passive,
                !self.layout_supported,
                self.field.is_password()
            );
            self.session.passed_by(input);
            return false;
        }
        if matches!(typed, keyboard::Typed::DeadKey) && input == KeyInput::Reset {
            // The accent joins the next letter in the app: leave that word
            // alone.
            self.session.passed_by(KeyInput::Key('\''));
            return false;
        }
        // Rule 2: the app may already have a key this old.
        if timing::too_late(key.time, now()) {
            trace!("late before the engine");
            self.session.passed_by(input);
            return false;
        }

        if let (true, KeyInput::Key(c)) = (self.focus.is_away(), input) {
            trace!("letter while focus is unsure");
            self.session.letter_while_unsure(c);
            self.unsure_letters = true;
            return false;
        }

        let pressed = PressedKey {
            key: vk,
            scan: key.scanCode as u16,
            extended: key.flags.contains(LLKHF_EXTENDED),
            shift: mods.shift,
            text: typed.char(),
        };
        let outcome = self.session.key(input, &mut self.field);
        if let KeyInput::Boundary(c) = input {
            self.last_boundary = Some(pressed);
            if matches!(c, '\n' | '\t') {
                self.recheck_field();
            }
        }
        if let KeyInput::BoundaryThenReset(_) = input {
            self.recheck_field();
        }
        if self.session.learned_changed().is_some() {
            self.save_learned();
        }
        match outcome {
            Outcome::Pass => false,
            Outcome::Send(steps) => {
                if timing::too_late(key.time, now()) {
                    trace!("late after the questions");
                    self.session.passed_by(input);
                    return false;
                }
                let sent = send::send(&steps, &pressed, self.last_boundary.as_ref());
                if !sent {
                    self.session.passed_by(input);
                }
                sent
            }
        }
    }
}
