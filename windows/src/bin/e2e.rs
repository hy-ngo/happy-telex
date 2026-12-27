//! Types real key events into a running test build of happyTelex and checks
//! the text that arrives, in a plain Windows text box and in Edge. For CI
//! (`.github/workflows/build-windows.yml`); needs the `test-input` feature,
//! without which happyTelex ignores keys sent by other programs.
//!
//! Usage: e2e <path to happyTelex.exe>

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    std::process::exit(e2e::run());
}

#[cfg(windows)]
mod e2e {
    use std::path::Path;
    use std::process::{Child, Command};
    use std::time::{Duration, Instant};
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::System::LibraryLoader::LoadLibraryW;
    use windows::Win32::UI::Accessibility::{
        CUIAutomation8, IUIAutomation, IUIAutomationValuePattern, UIA_ValuePatternId,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        MapVirtualKeyW, SendInput, SetFocus, VkKeyScanW, INPUT, INPUT_0, INPUT_KEYBOARD,
        KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, VIRTUAL_KEY, VK_BACK,
        VK_CAPITAL, VK_CONTROL, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_TAB,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DispatchMessageW, EnumWindows, FindWindowW, GetForegroundWindow,
        GetWindowTextW, IsWindowVisible, PeekMessageW, SetForegroundWindow, SetWindowTextW,
        ShowWindow, TranslateMessage, MSG, PM_REMOVE, SW_RESTORE, SW_SHOW, WINDOW_EX_STYLE,
        WINDOW_STYLE, WS_CHILD, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
    };

    /// Same value as in `win/hook.rs`.
    const TEST_MARKER: usize = 0x4854_5445;
    const ES_MULTILINE: u32 = 4;
    const ES_PASSWORD: u32 = 0x20;

    #[derive(Default)]
    struct Report {
        failed: usize,
        passed: usize,
    }

    impl Report {
        fn check(&mut self, name: &str, got: &str, want: &str) {
            if got == want {
                self.passed += 1;
                println!("ok    {name}: {got:?}");
            } else {
                self.failed += 1;
                println!("FAIL  {name}: got {got:?}, want {want:?}");
            }
        }
    }

    pub fn run() -> i32 {
        let app = std::env::args().nth(1).expect("path to happyTelex.exe");
        let mut report = Report::default();
        // SAFETY: first COM call on this thread.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let mut running = Command::new(&app).spawn().expect("start happyTelex");
        let started = wait(10, || main_window().is_some());
        report.check("happyTelex starts", &started.to_string(), "true");
        pause(500);

        text_box(&mut report);
        rich_text_box(&mut report);
        browser(&mut report);
        files(&mut report);

        let _ = Command::new(&app).arg("--quit").status();
        let mut gone = false;
        wait(5, || {
            gone = matches!(running.try_wait(), Ok(Some(_)));
            gone
        });
        report.check("happyTelex quits", &gone.to_string(), "true");
        if !gone {
            let _ = running.kill();
        }
        println!("{} passed, {} failed", report.passed, report.failed);
        i32::from(report.failed > 0)
    }

    fn main_window() -> Option<HWND> {
        // SAFETY: a constant string.
        unsafe { FindWindowW(w!("happyTelexMain"), None) }.ok()
    }

    /// Lets this program's own window handle its messages.
    fn pump() {
        let mut msg = MSG::default();
        // SAFETY: an ordinary message loop on this thread.
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    fn pause(ms: u64) {
        let end = Instant::now() + Duration::from_millis(ms);
        loop {
            pump();
            if Instant::now() >= end {
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn wait(seconds: u64, mut done: impl FnMut() -> bool) -> bool {
        let end = Instant::now() + Duration::from_secs(seconds);
        while Instant::now() < end {
            if done() {
                return true;
            }
            pause(50);
        }
        false
    }

    fn event(key: VIRTUAL_KEY, up: bool) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: key,
                    // SAFETY: no preconditions.
                    wScan: unsafe { MapVirtualKeyW(u32::from(key.0), MAPVK_VK_TO_VSC) } as u16,
                    dwFlags: if up {
                        KEYEVENTF_KEYUP
                    } else {
                        KEYBD_EVENT_FLAGS(0)
                    },
                    time: 0,
                    dwExtraInfo: TEST_MARKER,
                },
            },
        }
    }

    fn send(events: &[INPUT]) {
        for e in events {
            // One call per event, like a keyboard.
            // SAFETY: a valid event with the right size.
            unsafe { SendInput(&[*e], size_of::<INPUT>() as i32) };
        }
    }

    fn press(key: VIRTUAL_KEY) {
        send(&[event(key, false), event(key, true)]);
    }

    fn with(modifier: VIRTUAL_KEY, key: VIRTUAL_KEY) {
        send(&[
            event(modifier, false),
            event(key, false),
            event(key, true),
            event(modifier, true),
        ]);
    }

    /// Types text; `⌫` is Backspace, `←` and `→` the arrows. On a thread of
    /// its own: sending a key waits for the hook, and the hook asks this
    /// program's window about its text, which must be free to answer.
    fn type_text(text: &str, gap: u64) {
        let text = text.to_string();
        let typing = std::thread::spawn(move || {
            for c in text.chars() {
                type_key(c);
                std::thread::sleep(Duration::from_millis(gap));
            }
        });
        while !typing.is_finished() {
            pause(1);
        }
        typing.join().expect("typing thread");
        pause(150);
    }

    fn type_key(c: char) {
        match c {
            '⌫' => press(VK_BACK),
            '←' => press(VK_LEFT),
            '→' => press(VK_RIGHT),
            '\n' => press(VK_RETURN),
            '\t' => press(VK_TAB),
            _ => {
                let mut unit = [0u16; 2];
                c.encode_utf16(&mut unit);
                // SAFETY: no preconditions.
                let code = unsafe { VkKeyScanW(unit[0]) };
                let key = VIRTUAL_KEY(code as u16 & 0xFF);
                if code >> 8 & 1 != 0 {
                    with(VK_SHIFT, key);
                } else {
                    press(key);
                }
            }
        }
    }

    fn window_text(window: HWND) -> String {
        let mut buffer = [0u16; 1024];
        // SAFETY: the buffer is passed with its size.
        let n = unsafe { GetWindowTextW(window, &mut buffer) };
        String::from_utf16_lossy(&buffer[..n.max(0) as usize])
    }

    fn bring_to_front(window: HWND) -> bool {
        wait(5, || {
            // SAFETY: plain calls on a window.
            unsafe {
                let _ = ShowWindow(window, SW_RESTORE);
                let _ = SetForegroundWindow(window);
                GetForegroundWindow() == window
            }
        })
    }

    fn edit(parent: HWND, style: u32, y: i32) -> HWND {
        // SAFETY: a standard control with constant strings.
        unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("EDIT"),
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(style),
                0,
                y,
                500,
                100,
                Some(parent),
                None,
                None,
                None,
            )
        }
        .expect("text box")
    }

    fn text_box(report: &mut Report) {
        // SAFETY: standard window classes with constant strings; used on
        // this thread only.
        let (window, plain, password) = unsafe {
            let window = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("#32770"),
                w!("happyTelex test"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                100,
                100,
                600,
                300,
                None,
                None,
                None,
                None,
            )
            .expect("window");
            let _ = ShowWindow(window, SW_SHOW);
            (
                window,
                edit(window, ES_MULTILINE, 0),
                edit(window, ES_PASSWORD, 110),
            )
        };
        let front = bring_to_front(window);
        report.check("test window is in front", &front.to_string(), "true");

        let focus = |field: HWND| {
            // SAFETY: our own controls.
            unsafe {
                let _ = SetWindowTextW(field, w!(""));
                let _ = SetFocus(Some(window));
                pause(50);
                let _ = SetFocus(Some(field));
            }
            pause(500);
        };
        let cases = [
            (
                "Vietnamese and English",
                "tooi cos meeting ",
                "tôi có meeting ",
            ),
            (
                "capitals with Shift",
                "Vieetj Nam DDaf Nawngx ",
                "Việt Nam Đà Nẵng ",
            ),
            ("punctuation", "dduowcj, khoong? (awn)", "được, không? (ăn)"),
            ("email", "max@gmail.com ", "max@gmail.com "),
            ("Backspace toggles", "last ⌫", "lát "),
            ("second Backspace deletes", "this ⌫⌫", "thí"),
            ("Space then Backspace toggles again", "as ⌫⌫ ⌫", "as "),
            (
                "Enter comes after the correction",
                "meeting\nhocj\n",
                "meeting\r\nhọc\r\n",
            ),
            ("toggle after Enter in the same box", "rust\n⌫", "rút\r\n"),
            ("the second switch of a word", "last ⌫", "lát "),
            ("is remembered", "last ", "lát "),
            ("arrows forget the word", "vie←→etj ", "vieẹt "),
        ];
        for (name, keys, want) in cases {
            focus(plain);
            type_text(keys, 20);
            report.check(name, &window_text(plain), want);
        }
        for gap in [0, 5] {
            focus(plain);
            type_text("tooi ddang gox raats nhanh trong meeting hoom nay. ", gap);
            report.check(
                &format!("fast typing, {gap} ms"),
                &window_text(plain),
                "tôi đang gõ rất nhanh trong meeting hôm nay. ",
            );
        }
        focus(plain);
        press(VK_CAPITAL);
        type_text("tooi cos ", 20);
        press(VK_CAPITAL);
        report.check("Caps Lock", &window_text(plain), "TÔI CÓ ");

        focus(plain);
        type_text("vie", 20);
        with(VK_CONTROL, VIRTUAL_KEY(u16::from(b'A')));
        pause(50);
        press(VK_RIGHT);
        type_text("etj ", 20);
        report.check("a shortcut forgets the word", &window_text(plain), "vieẹt ");

        focus(password);
        type_text("tooi Minhs ", 20);
        report.check(
            "password box gets Telex",
            &window_text(password),
            "tôi Mính ",
        );
        let before = learned_file();
        focus(password);
        type_text("fast ⌫. fast ⌫", 20);
        println!("      two toggles in it: {:?}", window_text(password));
        report.check("two toggles there teach nothing", &learned_file(), &before);
        // SAFETY: our own window.
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(window);
        }
    }

    /// The text box of WordPad, and of Notepad on Windows 11.
    fn rich_text_box(report: &mut Report) {
        // SAFETY: a system library and standard classes with constant
        // strings; used on this thread only.
        let (window, field) = unsafe {
            let _ = LoadLibraryW(w!("Msftedit.dll"));
            let window = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("#32770"),
                w!("happyTelex rich text test"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                100,
                100,
                600,
                300,
                None,
                None,
                None,
                None,
            )
            .expect("window");
            let field = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("RICHEDIT50W"),
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_MULTILINE),
                0,
                0,
                500,
                200,
                Some(window),
                None,
                None,
                None,
            )
            .expect("rich text box");
            (window, field)
        };
        let front = bring_to_front(window);
        report.check("rich text window is in front", &front.to_string(), "true");
        for (name, keys, want) in [
            ("rich text", "tooi cos meeting ", "tôi có meeting "),
            ("rich text: Backspace toggles", "bus ⌫", "bú "),
            ("rich text: toggles again", "bar ⌫⌫ ⌫", "bar "),
        ] {
            // SAFETY: our own controls.
            unsafe {
                let _ = SetWindowTextW(field, w!(""));
                let _ = SetFocus(Some(window));
                pause(50);
                let _ = SetFocus(Some(field));
            }
            pause(500);
            type_text(keys, 20);
            report.check(name, &window_text(field), want);
        }
        // SAFETY: our own window.
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(window);
        }
    }

    const PAGE: &str = r#"<!doctype html><meta charset="utf-8"><title>ready</title>
<textarea id="t" autofocus></textarea><input id="u"><input id="p" type="password">
<div id="c" contenteditable style="border:1px solid;min-height:2em"></div>
<script>
const c = document.getElementById("c");
c.addEventListener("input", () => { document.title = "c[" + c.innerText.replace(/[ \u00a0]/g, "_").replaceAll("\n", "|") + "]"; });
for (const e of document.querySelectorAll("textarea,input"))
  e.addEventListener("input", () => { document.title = e.id + "[" + e.value.replaceAll(" ", "_").replaceAll("\n", "|") + "]"; });
</script>"#;

    /// The browser window whose title contains `text`.
    fn window_with(text: &str) -> Option<HWND> {
        struct Search<'a> {
            text: &'a str,
            found: Option<HWND>,
        }
        unsafe extern "system" fn visit(window: HWND, param: LPARAM) -> windows::core::BOOL {
            // SAFETY: `param` is the `Search` below, alive during the call.
            let search = unsafe { &mut *(param.0 as *mut Search) };
            // SAFETY: a plain query.
            if unsafe { IsWindowVisible(window) }.as_bool()
                && window_text(window).contains(search.text)
            {
                search.found = Some(window);
                return false.into();
            }
            true.into()
        }
        let mut search = Search { text, found: None };
        // SAFETY: `search` outlives the call.
        unsafe {
            let _ = EnumWindows(Some(visit), LPARAM(&mut search as *mut Search as isize));
        }
        search.found
    }

    struct Browser(Child);
    impl Drop for Browser {
        fn drop(&mut self) {
            let _ = Command::new("taskkill")
                .args(["/F", "/T", "/PID", &self.0.id().to_string()])
                .output();
        }
    }

    fn browser(report: &mut Report) {
        let edge = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";
        if !Path::new(edge).exists() {
            println!("skip  Edge is not installed");
            return;
        }
        let folder = std::env::temp_dir().join("happytelex-e2e");
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("temporary folder");
        let page = folder.join("page.html");
        std::fs::write(&page, PAGE).expect("test page");
        let _edge = Browser(
            Command::new(edge)
                .arg(format!(
                    "--user-data-dir={}",
                    folder.join("profile").display()
                ))
                .args([
                    "--no-first-run",
                    "--no-default-browser-check",
                    "--new-window",
                ])
                .arg(format!(
                    "file:///{}",
                    page.display().to_string().replace('\\', "/")
                ))
                .spawn()
                .expect("start Edge"),
        );
        let mut window = None;
        wait(60, || {
            window = window_with("ready");
            window.is_some()
        });
        let Some(window) = window else {
            report.check("Edge opens the test page", "no window", "a window");
            return;
        };
        let front = bring_to_front(window);
        report.check("Edge is in front", &front.to_string(), "true");
        pause(3000);

        let value = |field: &str| {
            let title = window_text(window);
            let start = title.find(&format!("{field}["))?;
            let end = title.find(']')?;
            title.get(start + field.len() + 1..end).map(String::from)
        };
        let clear = || {
            with(VK_CONTROL, VIRTUAL_KEY(u16::from(b'A')));
            pause(50);
            press(VK_BACK);
            pause(300);
        };
        let cases = [
            (
                "Edge: Vietnamese and English",
                "tooi cos meeting ",
                "tôi_có_meeting_",
            ),
            ("Edge: Backspace toggles", "car ⌫", "car_"),
            ("Edge: toggles again", "been ⌫⌫ ⌫", "bên_"),
            (
                "Edge: Enter after the correction",
                "meeting\nhocj\n",
                "meeting|học|",
            ),
        ];
        for (name, keys, want) in cases {
            type_text(keys, 60);
            pause(300);
            report.check(name, &value("t").unwrap_or_default(), want);
            clear();
        }
        type_text("tooi ddang gox raats nhanh trong meeting hoom nay. ", 5);
        pause(500);
        report.check(
            "Edge: fast typing",
            &value("t").unwrap_or_default(),
            "tôi_đang_gõ_rất_nhanh_trong_meeting_hôm_nay._",
        );

        press(VK_TAB);
        pause(600);
        type_text("tooi ddi hocj ", 40);
        pause(300);
        report.check(
            "Edge: next field",
            &value("u").unwrap_or_default(),
            "tôi_đi_học_",
        );

        press(VK_TAB);
        pause(600);
        type_text("tooi Minhs ", 40);
        pause(300);
        report.check(
            "Edge: password field gets Telex",
            &value("p").unwrap_or_default(),
            "tôi_Mính_",
        );
        clear();
        let before = learned_file();
        type_text("fast ⌫. fast ⌫", 60);
        pause(300);
        println!("      two toggles in it: {:?}", value("p"));
        report.check(
            "Edge: two toggles there teach nothing",
            &learned_file(),
            &before,
        );

        // Zalo, Messenger, Gmail: an editable area, not a text field. It
        // keeps a space at the end of the line as a no-break space.
        press(VK_TAB);
        pause(600);
        for (name, keys, want) in [
            (
                "Edge: editable area",
                "tooi cos meeting ",
                "tôi_có_meeting_",
            ),
            ("Edge: editable area, Backspace toggles", "has ⌫", "há_"),
            ("Edge: editable area, toggles again", "his ⌫⌫ ⌫", "his_"),
            (
                "Edge: editable area, in a sentence",
                "tooi ddi list ⌫",
                "tôi_đi_lít_",
            ),
        ] {
            type_text(keys, 60);
            pause(300);
            report.check(name, &value("c").unwrap_or_default(), want);
            clear();
        }

        for (keys, want) in [("hoom ", "hôm "), ("car ", "cả "), ("vieetj ", "việt ")] {
            with(VK_CONTROL, VIRTUAL_KEY(u16::from(b'L')));
            pause(600);
            type_text(keys, 80);
            pause(400);
            let got = focused_value().unwrap_or_default();
            report.check(&format!("Edge: address bar, {keys}"), &got, want);
        }
    }

    /// The text of the focused field, from UI Automation.
    fn focused_value() -> windows::core::Result<String> {
        // SAFETY: calls on live objects, on the thread that made them.
        unsafe {
            let automation: IUIAutomation =
                CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
            let pattern: IUIAutomationValuePattern = automation
                .GetFocusedElement()?
                .GetCurrentPatternAs(UIA_ValuePatternId)?;
            Ok(String::from_utf16_lossy(&pattern.CurrentValue()?))
        }
    }

    /// The saved learned words, without spaces.
    fn learned_file() -> String {
        pause(300);
        let folder = std::env::var("LOCALAPPDATA").expect("LOCALAPPDATA");
        std::fs::read_to_string(Path::new(&folder).join(r"Happy Telex\learned-words.json"))
            .unwrap_or_default()
            .split_whitespace()
            .collect()
    }

    /// `last` was switched twice above, so it is learned; nothing else may be
    /// on disk.
    fn files(report: &mut Report) {
        let folder =
            Path::new(&std::env::var("LOCALAPPDATA").expect("LOCALAPPDATA")).join("Happy Telex");
        let mut names: Vec<String> = std::fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|f| f.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        report.check(
            "only the learned words are saved",
            &names.join(", "),
            "learned-words.json",
        );
        report.check(
            "the saved list",
            &learned_file(),
            r#"{"version":1,"words":[{"reading":"vietnamese","word":"last"}]}"#,
        );
    }
}
