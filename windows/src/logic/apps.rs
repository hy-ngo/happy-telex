//! Programs that matter by name: the built-in excluded list, other
//! Vietnamese typing programs, and the parts of Windows that come to the
//! front when the user opens the tray menu.

/// SPEC 6, rule 4: programs where happyTelex is fully passive.
pub const EXCLUDED: &[&str] = &[
    // Terminals
    "WindowsTerminal.exe",
    "OpenConsole.exe",
    // Also stands for every program in a classic console window (cmd,
    // PowerShell, Python...).
    "conhost.exe",
    "mintty.exe",
    "wezterm-gui.exe",
    "alacritty.exe",
    "putty.exe",
    "MobaXterm.exe",
    "Tabby.exe",
    // Password managers
    "1Password.exe",
    "Bitwarden.exe",
    "KeePass.exe",
    "KeePassXC.exe",
    "Enpass.exe",
    "Dashlane.exe",
    // Remote desktops and virtual machines: the other computer may have its
    // own Vietnamese typing.
    "mstsc.exe",
    "msrdc.exe",
    "vmconnect.exe",
    "vmware.exe",
    "vmplayer.exe",
    "VirtualBoxVM.exe",
    "AnyDesk.exe",
    "TeamViewer.exe",
];

/// Another Vietnamese typing program, if `program` is one: its name for the
/// menu. Two of them at once garble every word.
pub fn vietnamese_typing_program(program: &str) -> Option<&'static str> {
    const FAMILIES: [(&str, &str); 3] = [
        ("unikey", "UniKey"),
        ("evkey", "EVKey"),
        ("openkey", "OpenKey"),
    ];
    let lower = program.to_ascii_lowercase();
    let stem = lower.strip_suffix(".exe")?;
    FAMILIES
        .iter()
        .find(|(prefix, _)| {
            // UniKeyNT.exe, EVKey64.exe, OpenKey32.exe, but not a longer
            // unrelated word.
            stem.strip_prefix(prefix)
                .is_some_and(|rest| matches!(rest, "" | "nt" | "32" | "64"))
        })
        .map(|(_, name)| *name)
}

/// True for windows of the taskbar, tray, Start and desktop. Opening the
/// tray menu brings one of them to the front first, so they are never "the
/// app the user was in".
pub fn is_shell_window(class: &str, program: &str) -> bool {
    matches!(
        class,
        "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "NotifyIconOverflowWindow"
            | "TopLevelWindowForOverflowXamlIsland"
            | "Progman"
            | "WorkerW"
            | "XamlExplorerHostIslandWindow"
    ) || [
        "StartMenuExperienceHost.exe",
        "ShellExperienceHost.exe",
        "SearchHost.exe",
    ]
    .iter()
    .any(|p| p.eq_ignore_ascii_case(program))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_typing_programs_are_recognised() {
        assert_eq!(vietnamese_typing_program("UniKeyNT.exe"), Some("UniKey"));
        assert_eq!(vietnamese_typing_program("unikey.exe"), Some("UniKey"));
        assert_eq!(vietnamese_typing_program("EVKey64.exe"), Some("EVKey"));
        assert_eq!(vietnamese_typing_program("OpenKey.exe"), Some("OpenKey"));
        assert_eq!(vietnamese_typing_program("OpenKeychain.exe"), None);
        assert_eq!(vietnamese_typing_program("happyTelex.exe"), None);
        assert_eq!(vietnamese_typing_program("unikey"), None);
    }

    #[test]
    fn the_taskbar_is_not_an_app() {
        assert!(is_shell_window("Shell_TrayWnd", "explorer.exe"));
        assert!(is_shell_window("x", "SearchHost.exe"));
        // A File Explorer window is an app like any other.
        assert!(!is_shell_window("CabinetWClass", "explorer.exe"));
    }
}
