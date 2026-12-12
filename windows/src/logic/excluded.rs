//! The user's changes to the excluded programs (SPEC 6, rule 4; D37, D68).
//! Only program file names such as `Zalo.exe` are kept, never anything typed.
//!
//! The file stores what the user added and which built-in entries they
//! removed, not the whole list, so a later version can ship new entries.
//! Names are compared without regard to case, as Windows does.

use super::apps;
use serde_json::{json, Value};

#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct ExcludedApps {
    added: Vec<String>,
    removed: Vec<String>,
}

fn find(list: &[String], id: &str) -> Option<usize> {
    list.iter().position(|x| x.eq_ignore_ascii_case(id))
}

fn built_in(id: &str) -> Option<&'static str> {
    apps::EXCLUDED
        .iter()
        .copied()
        .find(|x| x.eq_ignore_ascii_case(id))
}

/// A program file name: at most 64 characters, ending in `.exe`, made of
/// letters, digits, space and a few signs. The file can never hold free text.
pub fn is_valid_id(id: &str) -> bool {
    id.len() <= 64
        && id.len() > 4
        && id
            .get(id.len() - 4..)
            .is_some_and(|e| e.eq_ignore_ascii_case(".exe"))
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || " .-_()+".contains(c))
}

impl ExcludedApps {
    pub fn contains(&self, id: &str) -> bool {
        match built_in(id) {
            Some(_) => find(&self.removed, id).is_none(),
            None => find(&self.added, id).is_some(),
        }
    }

    /// Adds a program. False (no change) if the name is not valid.
    pub fn add(&mut self, id: &str) -> bool {
        if !is_valid_id(id) {
            return false;
        }
        if built_in(id).is_some() {
            if let Some(i) = find(&self.removed, id) {
                self.removed.remove(i);
            }
        } else if find(&self.added, id).is_none() {
            self.added.push(id.to_string());
        }
        true
    }

    pub fn remove(&mut self, id: &str) {
        if let Some(name) = built_in(id) {
            if find(&self.removed, id).is_none() {
                self.removed.push(name.to_string());
            }
        } else if let Some(i) = find(&self.added, id) {
            self.added.remove(i);
        }
    }

    /// What the user added, for the menu.
    pub fn added(&self) -> &[String] {
        &self.added
    }

    /// Built-in programs still in effect.
    pub fn built_in_count(&self) -> usize {
        apps::EXCLUDED.len() - self.removed.len()
    }

    /// Built-in programs still in effect, for the menu.
    pub fn built_in(&self) -> impl Iterator<Item = &'static str> + '_ {
        apps::EXCLUDED
            .iter()
            .copied()
            .filter(|x| find(&self.removed, x).is_none())
    }

    pub fn encode(&self) -> String {
        let sorted = |list: &[String]| {
            let mut v = list.to_vec();
            v.sort();
            v
        };
        let v = json!({
            "version": 1,
            "added": sorted(&self.added),
            "removed": sorted(&self.removed),
        });
        format!("{v:#}")
    }

    /// The saved changes. A damaged file counts as no changes.
    pub fn decode(text: &str) -> Self {
        let mut out = ExcludedApps::default();
        let Ok(v) = serde_json::from_str::<Value>(text) else {
            return out;
        };
        if v["version"] != 1 {
            return out;
        }
        let names = |key: &str| -> Vec<String> {
            v[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        };
        for id in names("added") {
            if built_in(&id).is_none() {
                out.add(&id);
            }
        }
        for id in names("removed") {
            if built_in(&id).is_some() {
                out.remove(&id);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_list_is_valid_and_has_no_doubles() {
        for (i, id) in apps::EXCLUDED.iter().enumerate() {
            assert!(is_valid_id(id), "{id}");
            assert!(
                !apps::EXCLUDED[..i]
                    .iter()
                    .any(|x| x.eq_ignore_ascii_case(id)),
                "{id} twice"
            );
        }
    }

    #[test]
    fn adding_and_removing() {
        let mut l = ExcludedApps::default();
        assert!(l.contains("windowsterminal.EXE"));
        assert!(!l.contains("Zalo.exe"));
        assert!(l.add("Zalo.exe"));
        assert!(l.add("zalo.exe"));
        assert_eq!(l.added(), ["Zalo.exe"]);
        assert!(l.contains("ZALO.exe"));
        l.remove("zalo.exe");
        assert!(!l.contains("Zalo.exe"));
        l.remove("windowsterminal.exe");
        assert!(!l.contains("WindowsTerminal.exe"));
        assert_eq!(l.built_in_count(), apps::EXCLUDED.len() - 1);
        assert!(l.add("WINDOWSTERMINAL.exe"));
        assert_eq!(l, ExcludedApps::default());
    }

    #[test]
    fn free_text_is_refused() {
        for id in [
            "",
            ".exe",
            "mật khẩu.exe",
            "my password",
            "a/b.exe",
            "a\\b.exe",
            "a\n.exe",
        ] {
            assert!(!is_valid_id(id), "{id:?}");
        }
        assert!(!is_valid_id(&format!("{}.exe", "a".repeat(61))));
        assert!(is_valid_id("Notepad++.exe"));
    }

    #[test]
    fn round_trip_and_damaged_files() {
        let mut l = ExcludedApps::default();
        l.add("Zalo.exe");
        l.remove("putty.exe");
        assert_eq!(ExcludedApps::decode(&l.encode()), l);
        for bad in ["", "not json", "[]", r#"{"version":2,"added":["a.exe"]}"#] {
            assert_eq!(ExcludedApps::decode(bad), ExcludedApps::default());
        }
        // Edited by hand: invalid names and names in the wrong list drop out.
        let odd = r#"{"version":1,"added":["hello world","mstsc.exe",3],"removed":["Zalo.exe"]}"#;
        assert_eq!(ExcludedApps::decode(odd), ExcludedApps::default());
    }
}
