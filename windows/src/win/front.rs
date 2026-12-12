//! Which app is in front, and whether happyTelex may type into it (SPEC 6,
//! rule 4).

use super::shared::App;
use windows::core::{w, BOOL, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM};
use windows::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TokenIntegrityLevel,
    TOKEN_MANDATORY_LABEL, TOKEN_QUERY,
};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, OpenProcess, OpenProcessToken,
    QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GetClassNameW, GetWindowThreadProcessId,
};

/// The app a window belongs to.
#[derive(Clone, Debug)]
pub struct Front {
    /// Empty when Windows does not say.
    pub app: App,
    pub class: String,
    pub process: u32,
    pub thread: u32,
    pub is_self: bool,
    /// Windows would silently drop our keys: the app runs as administrator
    /// and we do not, or we cannot tell.
    pub out_of_reach: bool,
}

/// Closes a handle when dropped.
struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: opened by us and closed once.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

pub fn class_name(window: HWND) -> String {
    let mut buffer = [0u16; 128];
    // SAFETY: the buffer is passed with its size.
    let n = unsafe { GetClassNameW(window, &mut buffer) };
    String::from_utf16_lossy(&buffer[..n.max(0) as usize])
}

fn owner(window: HWND) -> (u32, u32) {
    let mut process = 0;
    // SAFETY: `process` outlives the call; a dead window gives 0.
    let thread = unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    (process, thread)
}

/// Store apps sit in a frame of another program; the app is the program
/// behind the inner window.
fn inner_window(frame: HWND) -> Option<HWND> {
    struct Search {
        frame_process: u32,
        found: Option<HWND>,
    }
    unsafe extern "system" fn visit(window: HWND, param: LPARAM) -> BOOL {
        // SAFETY: `param` is the `Search` below, alive during the whole
        // enumeration.
        let search = unsafe { &mut *(param.0 as *mut Search) };
        if owner(window).0 != search.frame_process
            && class_name(window) == "Windows.UI.Core.CoreWindow"
        {
            search.found = Some(window);
            return false.into();
        }
        true.into()
    }
    let mut search = Search {
        frame_process: owner(frame).0,
        found: None,
    };
    // SAFETY: `search` outlives the call, which does not keep the pointer.
    unsafe {
        let _ = EnumChildWindows(
            Some(frame),
            Some(visit),
            LPARAM(&mut search as *mut Search as isize),
        );
    }
    search.found
}

fn program_path(process: &Handle) -> Option<String> {
    let mut buffer = vec![0u16; 1024];
    let mut len = buffer.len() as u32;
    // SAFETY: the buffer is passed with its size.
    unsafe {
        QueryFullProcessImageNameW(
            process.0,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut len,
        )
        .ok()?;
    }
    Some(String::from_utf16_lossy(&buffer[..len as usize]))
}

/// Windows' privilege level of a process (higher is more privileged).
fn integrity(process: HANDLE) -> Option<u32> {
    // SAFETY: the token is closed by `Handle`; the buffer is aligned for the
    // structure and passed with its size; the SID lies inside the buffer.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(process, TOKEN_QUERY, &mut token).ok()?;
        let token = Handle(token);
        let mut buffer = [0u64; 32];
        let mut len = 0;
        GetTokenInformation(
            token.0,
            TokenIntegrityLevel,
            Some(buffer.as_mut_ptr().cast()),
            size_of_val(&buffer) as u32,
            &mut len,
        )
        .ok()?;
        let sid = (*buffer.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        let count = *GetSidSubAuthorityCount(sid);
        Some(*GetSidSubAuthority(sid, u32::from(count.checked_sub(1)?)))
    }
}

fn out_of_reach(process: Option<&Handle>) -> bool {
    // SAFETY: a pseudo handle that needs no closing.
    let own = integrity(unsafe { GetCurrentProcess() });
    match (process.and_then(|p| integrity(p.0)), own) {
        (Some(theirs), Some(own)) => theirs > own,
        _ => true,
    }
}

pub fn describe(window: HWND) -> Front {
    let class = class_name(window);
    let real = if class == "ApplicationFrameWindow" {
        inner_window(window).unwrap_or(window)
    } else {
        window
    };
    let (process, thread) = owner(real);
    // SAFETY: the handle is closed by `Handle`.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) }
        .ok()
        .map(Handle);
    let path = handle.as_ref().and_then(program_path).unwrap_or_default();
    let program = if class == "ConsoleWindowClass" {
        // Windows names the program running inside the console; all of them
        // are terminals.
        "conhost.exe".to_string()
    } else {
        path.rsplit('\\').next().unwrap_or_default().to_string()
    };
    Front {
        app: App { program, path },
        class,
        process,
        thread,
        // SAFETY: no preconditions.
        is_self: process == unsafe { GetCurrentProcessId() },
        out_of_reach: out_of_reach(handle.as_ref()),
    }
}

/// The app's name from its version information, for the menu.
pub fn display_name(app: &App) -> String {
    description(&app.path).unwrap_or_else(|| {
        let p = &app.program;
        p.strip_suffix(".exe").unwrap_or(p).to_string()
    })
}

fn description(path: &str) -> Option<String> {
    if path.is_empty() {
        return None;
    }
    let path: Vec<u16> = path.encode_utf16().chain([0]).collect();
    // SAFETY: strings are null-terminated; the block has the size Windows
    // asked for, and the returned pointers lie inside it.
    unsafe {
        let path = PCWSTR(path.as_ptr());
        let size = GetFileVersionInfoSizeW(path, None);
        if size == 0 {
            return None;
        }
        // u32 items keep the block aligned.
        let mut block = vec![0u32; (size as usize).div_ceil(4)];
        GetFileVersionInfoW(path, None, size, block.as_mut_ptr().cast()).ok()?;
        let mut data = std::ptr::null_mut();
        let mut len = 0;
        if !VerQueryValueW(
            block.as_ptr().cast(),
            w!("\\VarFileInfo\\Translation"),
            &mut data,
            &mut len,
        )
        .as_bool()
            || len < 4
        {
            return None;
        }
        let language = *data.cast::<[u16; 2]>();
        let key: Vec<u16> = format!(
            "\\StringFileInfo\\{:04x}{:04x}\\FileDescription",
            language[0], language[1]
        )
        .encode_utf16()
        .chain([0])
        .collect();
        if !VerQueryValueW(
            block.as_ptr().cast(),
            PCWSTR(key.as_ptr()),
            &mut data,
            &mut len,
        )
        .as_bool()
            || len == 0
        {
            return None;
        }
        let text = std::slice::from_raw_parts(data.cast::<u16>(), len as usize);
        let text = String::from_utf16_lossy(text);
        let text = text.trim_matches(['\0', ' ']);
        (!text.is_empty()).then(|| text.chars().take(60).collect())
    }
}
