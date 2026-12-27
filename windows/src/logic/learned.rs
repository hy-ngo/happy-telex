//! The learned-words file and how a learned word is shown (SPEC, Learning;
//! D32). Same file format as on the Mac. Each entry is a word and its
//! preferred reading; nothing else typed is ever stored.

use happy_telex_core::telex::Word;
use happy_telex_core::{LearnedWord, Reading, MAX_LEARNED};
use serde_json::{json, Value};

pub fn encode(words: &[LearnedWord]) -> String {
    let list: Vec<Value> = words
        .iter()
        .map(|w| {
            let reading = match w.reading() {
                Reading::English => "english",
                Reading::Vietnamese => "vietnamese",
            };
            json!({ "word": w.word(), "reading": reading })
        })
        .collect();
    format!("{:#}", json!({ "version": 1, "words": list }))
}

/// The saved list. A damaged file counts as empty.
pub fn decode(text: &str) -> Vec<LearnedWord> {
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    if v["version"] != 1 {
        return Vec::new();
    }
    v["words"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| {
            let reading = match w["reading"].as_str()? {
                "english" => Reading::English,
                "vietnamese" => Reading::Vietnamese,
                _ => return None,
            };
            LearnedWord::new(w["word"].as_str()?, reading)
        })
        .take(MAX_LEARNED)
        .collect()
}

/// The menu line for a learned word: `last → lát`.
pub fn menu_title(word: &LearnedWord) -> String {
    let form: String = match word.reading() {
        Reading::English => word.word().into(),
        Reading::Vietnamese => Word::from_keys(word.word())
            .output()
            .as_chars()
            .iter()
            .collect(),
    };
    format!("{} → {form}", word.word())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_damaged_files() {
        let list = vec![
            LearnedWord::new("last", Reading::Vietnamese).unwrap(),
            LearnedWord::new("car", Reading::English).unwrap(),
        ];
        assert_eq!(decode(&encode(&list)), list);
        for bad in [
            "",
            "nope",
            r#"{"version":2,"words":[]}"#,
            r#"{"version":1}"#,
        ] {
            assert!(decode(bad).is_empty());
        }
    }

    #[test]
    fn reads_the_file_the_mac_app_writes() {
        let mac = r#"{
  "version" : 1,
  "words" : [
    { "reading" : "vietnamese", "word" : "last" },
    { "reading" : "klingon", "word" : "car" },
    { "reading" : "english", "word" : "lát" }
  ]
}"#;
        let got = decode(mac);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].word(), "last");
    }

    #[test]
    fn titles() {
        let vi = LearnedWord::new("last", Reading::Vietnamese).unwrap();
        let en = LearnedWord::new("car", Reading::English).unwrap();
        assert_eq!(menu_title(&vi), "last → lát");
        assert_eq!(menu_title(&en), "car → car");
    }
}
