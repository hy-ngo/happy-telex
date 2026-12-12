//! What the tray icon and the top of the menu say (D51, SPEC 6 rule 5).

pub const APP_NAME: &str = "happyTelex";

/// Whether happyTelex is typing, and if not, why.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Status {
    /// Turned off from the menu. Not saved: on at every start (D51).
    pub turned_off: bool,
    /// Another Vietnamese typing program is running.
    pub other_program: Option<&'static str>,
    /// The layout in use is not one happyTelex works with; its name.
    pub other_layout: Option<String>,
}

impl Status {
    pub fn is_dimmed(&self) -> bool {
        self.turned_off || self.other_program.is_some() || self.other_layout.is_some()
    }

    /// Lines for the top of the menu. The first reason that applies is
    /// shown; fixing a later one would not help.
    pub fn menu_lines(&self) -> Vec<String> {
        if self.turned_off {
            vec![format!("{APP_NAME} đang tắt")]
        } else if let Some(name) = self.other_program {
            vec![
                format!("Tạm dừng: {name} đang chạy"),
                format!("Thoát {name} để gõ với {APP_NAME}"),
            ]
        } else if let Some(name) = &self.other_layout {
            vec![
                "Tạm dừng: đang dùng bộ gõ khác".to_string(),
                format!("Bộ gõ đang chọn: {name}"),
                format!("Chuyển sang bàn phím US để gõ với {APP_NAME}"),
            ]
        } else {
            Vec::new()
        }
    }

    pub fn tool_tip(&self) -> String {
        if self.turned_off {
            format!("{APP_NAME} — Đang tắt")
        } else if let Some(name) = self.other_program {
            format!("{APP_NAME} — Tạm dừng: {name} đang chạy")
        } else if self.other_layout.is_some() {
            format!("{APP_NAME} — Tạm dừng: đang dùng bộ gõ khác")
        } else {
            APP_NAME.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_says_nothing() {
        let s = Status::default();
        assert!(!s.is_dimmed());
        assert!(s.menu_lines().is_empty());
        assert_eq!(s.tool_tip(), "happyTelex");
    }

    #[test]
    fn off_wins_then_the_other_program_then_the_layout() {
        let mut s = Status {
            turned_off: true,
            other_program: Some("UniKey"),
            other_layout: Some("Tiếng Nhật".into()),
        };
        assert!(s.is_dimmed());
        assert_eq!(s.menu_lines(), ["happyTelex đang tắt"]);
        s.turned_off = false;
        assert_eq!(s.menu_lines()[0], "Tạm dừng: UniKey đang chạy");
        s.other_program = None;
        assert_eq!(s.menu_lines()[1], "Bộ gõ đang chọn: Tiếng Nhật");
        assert!(s.is_dimmed());
    }
}
