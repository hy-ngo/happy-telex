//! The tray icon, its menu and the hidden main window (SPEC 7). Same items
//! and words as the Mac menu; nothing typed is ever shown.

use super::shared::{lock, Command, SHARED};
use super::{autostart, files, front, hook, keyboard, show_notice_message, WINDOW_CLASS};
use happy_telex_core::LearnedWord;
use happy_telex_windows::logic::session::Session;
use happy_telex_windows::logic::status::{Status, APP_NAME};
use happy_telex_windows::logic::{apps, excluded, learned};
use std::cell::RefCell;
use std::sync::atomic::Ordering;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{
    WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
};
use windows::Win32::UI::Controls::{
    TaskDialogIndirect, TASKDIALOGCONFIG, TASKDIALOG_BUTTON, TDF_ALLOW_DIALOG_CANCELLATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, HKL};
use windows::Win32::UI::Shell::{
    ShellExecuteW, Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP,
    NIIF_NONE, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, NIN_SELECT, NOTIFYICONDATAW,
    NOTIFYICON_VERSION_4,
};
use windows::Win32::UI::TextServices::{
    CLSID_TF_InputProcessorProfiles, ITfInputProcessorProfileMgr, GUID_TFCAT_TIP_KEYBOARD,
    TF_INPUTPROCESSORPROFILE, TF_PROFILETYPE_INPUTPROCESSOR,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
    DestroyWindow, DispatchMessageW, GetForegroundWindow, GetMessageW, GetSystemMetrics,
    LoadImageW, MessageBoxW, PostMessageW, PostQuitMessage, RegisterClassW, RegisterWindowMessageW,
    SetForegroundWindow, SetTimer, TrackPopupMenuEx, HICON, HMENU, IMAGE_ICON, LR_DEFAULTCOLOR,
    MB_ICONWARNING, MB_OK, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING, MSG,
    PBT_APMRESUMEAUTOMATIC, SM_CXSMICON, SM_CYSMICON, SW_SHOWNORMAL, TPM_NONOTIFY, TPM_RETURNCMD,
    TPM_RIGHTBUTTON, WINDOW_EX_STYLE, WM_APP, WM_CLOSE, WM_CONTEXTMENU, WM_DESTROY, WM_NULL,
    WM_POWERBROADCAST, WM_SETTINGCHANGE, WM_TIMER, WM_WTSSESSION_CHANGE, WNDCLASSW, WS_OVERLAPPED,
    WTS_SESSION_UNLOCK,
};

const GUIDE: PCWSTR =
    w!("https://github.com/hy-ngo/happy-telex/blob/main/docs/HUONG-DAN.md#windows");
const WM_TRAY: u32 = WM_APP + 1;
const ICON_ID: u32 = 1;
/// The icon was chosen with the keyboard (missing from the `windows` crate).
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;
const LANG_VIETNAMESE: u16 = 0x042A;

/// What a menu item does.
enum Action {
    SwitchOnOff,
    AddExcluded(String),
    RemoveExcluded(String),
    ForgetLearned(String),
    ClearLearned,
    ToggleAutostart,
    OpenGuide,
    Quit,
}

struct Tray {
    window: HWND,
    instance: HINSTANCE,
    icon: HICON,
    /// What is shown now: status and whether the taskbar is light.
    shown: Option<(Status, bool)>,
    status: Status,
    ticks: u32,
    other_program: Option<&'static str>,
    /// Layout of the app the user was last in.
    layout: HKL,
    profiles: Option<ITfInputProcessorProfileMgr>,
    menu_open: bool,
    taskbar_created: u32,
    show_notice: u32,
}

thread_local! {
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
}

fn with_tray<R>(f: impl FnOnce(&mut Tray) -> R) -> Option<R> {
    TRAY.with(|t| t.try_borrow_mut().ok().and_then(|mut t| t.as_mut().map(f)))
}

pub fn run(first_run: bool) {
    let words = learned::decode(&files::load(files::LEARNED));
    let session = Session::new(&words);
    *lock(&SHARED.learned) = session.learned().to_vec();
    *lock(&SHARED.excluded) = excluded::ExcludedApps::decode(&files::load(files::EXCLUDED));

    let (tx, rx) = std::sync::mpsc::channel();
    hook::start(session, tx);
    if rx.recv() != Ok(true) {
        message(
            "happyTelex không chạy được",
            "Windows không cho happyTelex đọc bàn phím.",
        );
        return;
    }

    // SAFETY: the class and window are created and used on this thread; all
    // strings are null-terminated constants.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let instance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: WINDOW_CLASS,
            ..Default::default()
        };
        RegisterClassW(&class);
        let Ok(window) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            WINDOW_CLASS,
            w!("happyTelex"),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        ) else {
            return;
        };
        let _ = WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);
        TRAY.with(|t| {
            *t.borrow_mut() = Some(Tray {
                window,
                instance,
                icon: HICON::default(),
                shown: None,
                status: Status::default(),
                ticks: 0,
                other_program: None,
                layout: HKL::default(),
                profiles: CoCreateInstance(
                    &CLSID_TF_InputProcessorProfiles,
                    None,
                    CLSCTX_INPROC_SERVER,
                )
                .ok(),
                menu_open: false,
                taskbar_created: RegisterWindowMessageW(w!("TaskbarCreated")),
                show_notice: show_notice_message(),
            });
        });
        with_tray(|t| {
            t.tick();
            if first_run {
                t.notice();
            }
        });
        SetTimer(Some(window), 1, 500, None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            DispatchMessageW(&msg);
        }
    }
    files::flush();
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_TRAY => {
            let event = lparam.0 as u32 & 0xFFFF;
            if matches!(event, WM_CONTEXTMENU | NIN_SELECT | NIN_KEYSELECT) {
                let at = POINT {
                    x: i32::from(wparam.0 as u16 as i16),
                    y: i32::from((wparam.0 >> 16) as u16 as i16),
                };
                open_menu(window, at);
            }
        }
        WM_TIMER => {
            with_tray(Tray::tick);
        }
        WM_SETTINGCHANGE => {
            with_tray(Tray::refresh_icon);
        }
        WM_POWERBROADCAST if wparam.0 as u32 == PBT_APMRESUMEAUTOMATIC => {
            SHARED.send(Command::ReinstallHooks);
        }
        WM_WTSSESSION_CHANGE if wparam.0 as u32 == WTS_SESSION_UNLOCK => {
            SHARED.send(Command::ReinstallHooks);
        }
        WM_CLOSE => {
            // SAFETY: our own window, on its own thread.
            unsafe {
                let _ = DestroyWindow(window);
            }
            return LRESULT(0);
        }
        WM_DESTROY => {
            with_tray(|t| t.notify(NIM_DELETE, &mut t.data()));
            // SAFETY: ends this thread's message loop.
            unsafe { PostQuitMessage(0) };
            return LRESULT(0);
        }
        _ => {
            let handled = with_tray(|t| {
                if message == t.taskbar_created {
                    // Explorer restarted and lost the icon.
                    t.shown = None;
                    t.refresh_icon();
                } else if message == t.show_notice {
                    t.notice();
                } else {
                    return false;
                }
                true
            });
            if handled == Some(true) {
                return LRESULT(0);
            }
        }
    }
    // SAFETY: passes on what Windows gave us.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

fn copy_text<const N: usize>(to: &mut [u16; N], text: &str) {
    // The last unit stays 0.
    for (slot, unit) in to[..N - 1].iter_mut().zip(text.encode_utf16()) {
        *slot = unit;
    }
}

impl Tray {
    fn data(&self) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.window,
            uID: ICON_ID,
            ..Default::default()
        }
    }

    fn notify(
        &self,
        what: windows::Win32::UI::Shell::NOTIFY_ICON_MESSAGE,
        data: &mut NOTIFYICONDATAW,
    ) -> bool {
        // SAFETY: the structure has its size filled in.
        unsafe { Shell_NotifyIconW(what, data).as_bool() }
    }

    /// Twice a second: the layout in use, and now and then the programs
    /// that are running.
    fn tick(&mut self) {
        if self.ticks.is_multiple_of(6) {
            self.other_program = other_typing_program();
            let other = self.other_program.is_some();
            if SHARED.other_program.swap(other, Ordering::SeqCst) != other {
                SHARED.send(Command::Refresh);
            }
        }
        self.ticks = self.ticks.wrapping_add(1);
        let method = self.vietnamese_method();
        SHARED.vietnamese_method.store(method, Ordering::SeqCst);

        // SAFETY: plain queries.
        let window = unsafe { GetForegroundWindow() };
        if !window.is_invalid() {
            let f = front::describe(window);
            // Keep the last answer while our own menu or the taskbar is in
            // front.
            if !f.is_self && !apps::is_shell_window(&f.class, &f.app.program) {
                // SAFETY: a plain query.
                self.layout = unsafe { GetKeyboardLayout(f.thread) };
            }
        }
        let supported = self.layout.is_invalid() || keyboard::is_supported(self.layout, method);
        self.status = Status {
            turned_off: SHARED.turned_off.load(Ordering::SeqCst),
            other_program: self.other_program,
            other_layout: (!supported).then(|| keyboard::language_name(self.layout)),
        };
        self.refresh_icon();
    }

    /// Whether Windows' own Vietnamese Telex or number-key method is on.
    fn vietnamese_method(&self) -> bool {
        let Some(profiles) = &self.profiles else {
            return false;
        };
        let mut profile = TF_INPUTPROCESSORPROFILE::default();
        // SAFETY: a call on a live object, on the thread that made it.
        let ok = unsafe { profiles.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut profile) };
        ok.is_ok()
            && profile.dwProfileType == TF_PROFILETYPE_INPUTPROCESSOR
            && profile.langid == LANG_VIETNAMESE
    }

    fn refresh_icon(&mut self) {
        let now = (self.status.clone(), autostart::taskbar_is_light());
        if self.shown.as_ref() == Some(&now) {
            return;
        }
        // Icon numbers in build.rs.
        let number: usize = match (now.1, now.0.is_dimmed()) {
            (true, false) => 2,
            (true, true) => 3,
            (false, false) => 4,
            (false, true) => 5,
        };
        // SAFETY: the icon is in our own .exe under this number; the old one
        // is destroyed after Windows has the new one.
        unsafe {
            let icon = LoadImageW(
                Some(self.instance),
                PCWSTR(number as *const u16),
                IMAGE_ICON,
                GetSystemMetrics(SM_CXSMICON),
                GetSystemMetrics(SM_CYSMICON),
                LR_DEFAULTCOLOR,
            )
            .map(|h| HICON(h.0))
            .unwrap_or_default();
            let mut data = self.data();
            data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP;
            data.uCallbackMessage = WM_TRAY;
            data.hIcon = icon;
            copy_text(&mut data.szTip, &now.0.tool_tip());
            let done = if self.shown.is_some() {
                self.notify(NIM_MODIFY, &mut data)
            } else {
                let added = self.notify(NIM_ADD, &mut data);
                let mut version = self.data();
                version.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                self.notify(NIM_SETVERSION, &mut version);
                added
            };
            if !self.icon.is_invalid() {
                let _ = DestroyIcon(self.icon);
            }
            self.icon = icon;
            // Not there yet (signing in, Explorer still starting): the next
            // tick tries again.
            self.shown = done.then_some(now);
        }
    }

    /// Tells the user where the icon is: Windows 11 hides new ones.
    fn notice(&mut self) {
        let mut data = self.data();
        data.uFlags = NIF_INFO;
        data.dwInfoFlags = NIIF_NONE;
        copy_text(&mut data.szInfoTitle, "happyTelex đang chạy");
        copy_text(
            &mut data.szInfo,
            "Biểu tượng happyTelex nằm ở góc phải thanh tác vụ. Nếu không thấy, bấm mũi tên ^. Bấm biểu tượng để mở menu.",
        );
        self.notify(NIM_MODIFY, &mut data);
    }
}

fn other_typing_program() -> Option<&'static str> {
    // SAFETY: the structure has its size filled in; the snapshot is closed
    // when it goes out of scope.
    unsafe {
        let snapshot =
            windows::core::Owned::new(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?);
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(*snapshot, &mut entry).is_ok();
        while more {
            let len = entry.szExeFile.iter().position(|u| *u == 0).unwrap_or(0);
            let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
            if let Some(found) = apps::vietnamese_typing_program(&name) {
                return Some(found);
            }
            more = Process32NextW(*snapshot, &mut entry).is_ok();
        }
    }
    None
}

// The menu

/// Builds menus and remembers what each item does.
struct Builder {
    actions: Vec<Action>,
}

impl Builder {
    fn menu() -> HMENU {
        // SAFETY: freed with the top menu in `open_menu`.
        unsafe { CreatePopupMenu() }.unwrap_or_default()
    }

    fn append(
        menu: HMENU,
        flags: windows::Win32::UI::WindowsAndMessaging::MENU_ITEM_FLAGS,
        id: usize,
        text: &str,
    ) {
        // A single & would underline the next letter.
        let text = HSTRING::from(text.replace('&', "&&"));
        // SAFETY: a live menu and a null-terminated string.
        unsafe {
            let _ = AppendMenuW(menu, flags, id, &text);
        }
    }

    fn note(menu: HMENU, text: &str) {
        Self::append(menu, MF_STRING | MF_GRAYED, 0, text);
    }

    fn line(menu: HMENU) {
        Self::append(menu, MF_SEPARATOR, 0, "");
    }

    fn submenu(menu: HMENU, text: &str, sub: HMENU) {
        Self::append(menu, MF_POPUP, sub.0 as usize, text);
    }

    fn item(&mut self, menu: HMENU, text: &str, checked: bool, action: Action) {
        self.actions.push(action);
        let flags = if checked {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        Self::append(menu, flags, self.actions.len(), text);
    }

    fn main(&mut self, status: &Status) -> HMENU {
        let menu = Self::menu();
        for text in status.menu_lines() {
            Self::note(menu, &text);
        }
        if status.is_dimmed() {
            Self::line(menu);
        }
        self.item(
            menu,
            &format!("Bật {APP_NAME}"),
            !status.turned_off,
            Action::SwitchOnOff,
        );
        Self::line(menu);
        Self::submenu(menu, "Ứng dụng bỏ qua", self.excluded());
        Self::submenu(menu, "Từ đã học", self.learned());
        Self::line(menu);
        self.item(
            menu,
            "Mở khi đăng nhập",
            autostart::is_on(),
            Action::ToggleAutostart,
        );
        self.item(menu, "Hướng dẫn sử dụng", false, Action::OpenGuide);
        Self::line(menu);
        self.item(menu, "Thoát", false, Action::Quit);
        Self::line(menu);
        Self::note(menu, &version_line());
        menu
    }

    fn excluded(&mut self) -> HMENU {
        let menu = Self::menu();
        Self::note(
            menu,
            &format!("{APP_NAME} không gõ tiếng Việt trong các ứng dụng này"),
        );
        Self::line(menu);
        let list = lock(&SHARED.excluded).clone();
        let mut added = list.added().to_vec();
        added.sort_by_key(|p| p.to_lowercase());
        for program in &added {
            let sub = self.remove_item(program);
            Self::submenu(menu, program, sub);
        }
        if list.built_in_count() > 0 {
            let sub = Self::menu();
            for program in list.built_in() {
                let row = self.remove_item(program);
                Self::submenu(sub, program, row);
            }
            Self::submenu(
                menu,
                &format!("{} ứng dụng mặc định", list.built_in_count()),
                sub,
            );
        } else if added.is_empty() {
            Self::note(menu, "Danh sách trống");
        }
        Self::line(menu);
        let last = lock(&SHARED.last_app).clone();
        match last.filter(|a| excluded::is_valid_id(&a.program)) {
            Some(app) => {
                let name = front::display_name(&app);
                if list.contains(&app.program) {
                    Self::note(menu, &format!("“{name}” đã có trong danh sách"));
                } else {
                    self.item(
                        menu,
                        &format!("Thêm “{name}”"),
                        false,
                        Action::AddExcluded(app.program),
                    );
                }
            }
            None => Self::note(menu, "Thêm ứng dụng đang dùng"),
        }
        menu
    }

    fn remove_item(&mut self, program: &str) -> HMENU {
        let menu = Self::menu();
        self.item(
            menu,
            "Bỏ khỏi danh sách",
            false,
            Action::RemoveExcluded(program.to_string()),
        );
        menu
    }

    fn learned(&mut self) -> HMENU {
        let menu = Self::menu();
        let mut words: Vec<LearnedWord> = lock(&SHARED.learned).clone();
        if words.is_empty() {
            Self::note(menu, "Chưa có từ nào");
            Self::note(
                menu,
                "Bấm Space và Backspace ngay sau từ vừa gõ để thay đổi cách viết từ đó.",
            );
            Self::note(
                menu,
                "Đổi cùng một từ như vậy hai lần, từ đó sẽ được ghi nhớ.",
            );
            return menu;
        }
        words.sort_by(|a, b| a.word().cmp(b.word()));
        for word in &words {
            let sub = Self::menu();
            self.item(
                sub,
                "Quên từ này",
                false,
                Action::ForgetLearned(word.word().to_string()),
            );
            Self::submenu(menu, &learned::menu_title(word), sub);
        }
        Self::line(menu);
        self.item(menu, "Xóa tất cả", false, Action::ClearLearned);
        menu
    }
}

fn version_line() -> String {
    let version = env!("CARGO_PKG_VERSION");
    match option_env!("HT_BUILD") {
        Some(build) => format!("{APP_NAME} {version} (bản {build})"),
        None => format!("{APP_NAME} {version}"),
    }
}

/// Shows the menu and runs what the user picks. The tray state is not
/// borrowed while the menu is open, so the timer keeps working.
fn open_menu(window: HWND, at: POINT) {
    let status = with_tray(|t| {
        if std::mem::replace(&mut t.menu_open, true) {
            None
        } else {
            Some(t.status.clone())
        }
    });
    let Some(Some(status)) = status else {
        return;
    };
    let mut builder = Builder {
        actions: Vec::new(),
    };
    let menu = builder.main(&status);
    // SAFETY: our own window and menu; destroying the menu also destroys its
    // submenus. The two window calls are what Windows documents for tray
    // menus, so a click elsewhere closes the menu.
    let chosen = unsafe {
        let _ = SetForegroundWindow(window);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let chosen = TrackPopupMenuEx(menu, flags.0, at.x, at.y, window, None).0;
        let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        chosen
    };
    if let Some(i) = (chosen as usize).checked_sub(1) {
        if i < builder.actions.len() {
            perform(window, builder.actions.swap_remove(i));
        }
    }
    with_tray(|t| {
        t.menu_open = false;
        t.tick();
    });
}

fn perform(window: HWND, action: Action) {
    match action {
        Action::SwitchOnOff => {
            SHARED.turned_off.fetch_xor(true, Ordering::SeqCst);
            SHARED.send(Command::Refresh);
        }
        Action::AddExcluded(program) => edit_excluded(|l| {
            l.add(&program);
        }),
        Action::RemoveExcluded(program) => edit_excluded(|l| l.remove(&program)),
        Action::ForgetLearned(word) => SHARED.send(Command::ForgetLearned(word)),
        Action::ClearLearned => {
            if confirm_clear(window) {
                SHARED.send(Command::ClearLearned);
            }
        }
        Action::ToggleAutostart => {
            if let Err(e) = autostart::set(!autostart::is_on()) {
                message(
                    "“Mở khi đăng nhập” không thay đổi được",
                    &e.message().to_string(),
                );
            }
        }
        Action::OpenGuide => {
            // SAFETY: constant strings; the browser opens the page, we do
            // not connect anywhere.
            unsafe {
                ShellExecuteW(None, w!("open"), GUIDE, None, None, SW_SHOWNORMAL);
            }
        }
        Action::Quit => {
            // SAFETY: our own window, on its own thread.
            unsafe {
                let _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
    }
}

fn edit_excluded(edit: impl FnOnce(&mut excluded::ExcludedApps)) {
    let text = {
        let mut list = lock(&SHARED.excluded);
        edit(&mut list);
        list.encode()
    };
    files::save(files::EXCLUDED, text);
    SHARED.send(Command::Refresh);
}

fn confirm_clear(window: HWND) -> bool {
    const CLEAR: i32 = 101;
    const CANCEL: i32 = 2; // IDCANCEL
    let buttons = [
        TASKDIALOG_BUTTON {
            nButtonID: CLEAR,
            pszButtonText: w!("Xóa tất cả"),
        },
        TASKDIALOG_BUTTON {
            nButtonID: CANCEL,
            pszButtonText: w!("Hủy"),
        },
    ];
    let config = TASKDIALOGCONFIG {
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        hwndParent: window,
        dwFlags: TDF_ALLOW_DIALOG_CANCELLATION,
        pszWindowTitle: w!("happyTelex"),
        pszMainInstruction: w!("Xóa tất cả từ đã học?"),
        pszContent: w!("Trả về mặc định. Tác vụ này không thể hoàn lại."),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: CANCEL,
        ..Default::default()
    };
    let mut pressed = 0;
    // SAFETY: the structure has its size filled in and everything it points
    // to outlives the call.
    let shown = unsafe { TaskDialogIndirect(&config, Some(&mut pressed), None, None) };
    shown.is_ok() && pressed == CLEAR
}

fn message(title: &str, text: &str) {
    let text = HSTRING::from(format!("{title}\n\n{text}"));
    // SAFETY: null-terminated strings.
    unsafe {
        MessageBoxW(None, &text, w!("happyTelex"), MB_OK | MB_ICONWARNING);
    }
}
