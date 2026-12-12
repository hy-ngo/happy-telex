//! Inline autocomplete in address bars (D52). The app fills in the rest of a
//! suggestion and selects it, so the first Backspace of a correction removes
//! the suggestion instead of a letter. Before such a correction the shell
//! asks whether a selection reaches the end of the field and, if so, sends
//! one more Backspace.

/// Programs that do this. Only these are asked: the question costs time on
/// every correction.
const PROGRAMS: [&str; 10] = [
    "chrome.exe",
    "chromium.exe",
    "msedge.exe",
    "brave.exe",
    "arc.exe",
    "vivaldi.exe",
    "opera.exe",
    "firefox.exe",
    "coccoc.exe",
    // The Run box and the File Explorer address bar.
    "explorer.exe",
];

pub fn may_suggest(program: &str) -> bool {
    PROGRAMS.iter().any(|p| p.eq_ignore_ascii_case(program))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_listed_programs_are_asked() {
        assert!(may_suggest("chrome.exe"));
        assert!(may_suggest("MSEdge.exe"));
        assert!(!may_suggest("notepad.exe"));
        assert!(!may_suggest(""));
    }
}
