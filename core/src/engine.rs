//! Decision engine (SPEC section 4; DECISIONS D3, D4, D8 to D11, D13 to D15,
//! D29, D30, D32, D35, D38, D46, D82, D83, D94).
//!
//! Feeds keys into a [`Word`]. While a word is being typed the screen shows
//! Vietnamese, and the raw keys as soon as the word looks English (D82, D83).
//! When a boundary key arrives, rules 0 to 4 decide the word and one edit puts it on screen.
//! Right after that boundary, Delete switches a decided word to its other
//! form (the Delete toggle), and two toggles of a tie word teach the engine
//! that word's default (learning). After a toggle, Delete (removing the
//! boundary) then Space offers the toggle again (D38).
//!
//! Safety invariant (SPEC section 6, rule 1): every backspace the engine asks
//! for removes a character the engine itself showed for the current word. The
//! engine never reaches into text it did not type since the last boundary,
//! reset or failed delete.
//!
//! Everything lives in fixed-size fields: no heap allocation, no OS calls.

use crate::early_data::{AFTER_ENGLISH, EARLY};
use crate::english::{self, MAX_WORD_LEN};
use crate::learn::{Key, LearnedWord, Learning, Undo};
use crate::syllable::{
    can_extend_to_syllable, has_tone_a_stop_final_forbids, is_valid_syllable,
    is_vietnamese_fragment, vowel_group_count,
};
use crate::telex::{without_tone, Word, MAX_WORD_KEYS};
use crate::tie::{self, Reading, TieClass};
use crate::typo::{self, Fix};
use crate::used;
use crate::{Action, ActionText, MAX_ACTION_BYTES};

// A whole word, in the widest UTF-8 encoding, always fits in one action, so
// the "does not fit" fallback below is defensive only (D29).
const _: () = assert!(MAX_WORD_KEYS * 4 <= MAX_ACTION_BYTES);

/// The longest word, in keys, in which Delete looks for several keys that made
/// one letter (D95). The longest syllables take 9 (`nghieengf`); the limit
/// keeps the search short.
const MAX_MARKED_KEYS: usize = 14;

/// How the boundary will treat the current word. Only [`Mode::Telex`] may show
/// anything but the raw keys (D82).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    /// Rules 1 to 4 run at the boundary.
    Telex,
    /// Nothing is decided (rule 0: text right after `. _ - / @ (`, or a word
    /// containing a digit).
    Literal,
    /// The keys can no longer become a Vietnamese syllable: they stay as
    /// typed, whatever follows.
    NotVietnamese,
    /// The word has more than 32 keys, so the engine does not know all of it.
    /// It is left alone until the next boundary or reset.
    Untracked,
}

/// Language of a certain word (SPEC section 2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lang {
    English,
    Vietnamese,
}

/// What the screen shows for a decided word.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Form {
    /// The Telex output.
    Output,
    /// The raw keys.
    Raw,
    /// The raw keys without the last one: a doubled key at the end of the
    /// word, the extra key removed (rule 4b, D35).
    RawButLast,
    /// Another word: a wrong key was fixed (D84). Its text is in [`Fix`].
    Fixed,
}

/// What a boundary decided about a word.
#[derive(Clone, Copy, Debug)]
struct Decision {
    /// The form to show.
    form: Form,
    /// The word's evidence for later tie words.
    evidence: Option<Lang>,
    /// The app made a choice the user may want undone: a tie word, a restored
    /// word or a doubled-key escape (D32).
    toggle: bool,
    /// A tie word that reached rule 3c, so a toggle counts for learning.
    learnable: bool,
}

/// A word the Delete toggle can switch, and how (D13, D32, D38).
#[derive(Clone, Copy, Debug)]
struct Switch {
    /// The word's keys.
    word: Word,
    /// The form the screen shows.
    from: Form,
    /// The form a toggle switches to.
    to: Form,
    /// For a tie word that reached rule 3c: the key learning counts.
    learn: Option<Key>,
    /// Set when `to` is the form the app chose at the boundary, so this
    /// toggle goes back to it: cancels the toggle that went away from it
    /// (D38: only where the word ends up counts).
    back: Option<Undo>,
    /// The text of [`Form::Fixed`].
    fix: Option<Fix>,
}

/// A Delete toggle on offer right after a boundary (SPEC section 4, D13).
#[derive(Clone, Copy, Debug)]
struct Toggle {
    /// The edit that switches the word to its other form and types the
    /// boundary key again.
    action: Action,
    /// The word and its forms.
    switch: Switch,
    /// The context after the boundary, without this word's evidence.
    context: [Option<Lang>; 2],
}

/// Where a toggled word is in "Delete, Space, Delete" (D38).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RepeatStage {
    /// The toggle was just applied: the screen shows the word and its
    /// boundary. A Delete next removes the boundary.
    Toggled,
    /// That Delete removed the boundary: the screen ends with the word.
    /// A Space next offers the toggle again.
    BoundaryGone,
}

/// The last toggled word, while the user may still repeat the toggle.
#[derive(Clone, Copy, Debug)]
struct Repeat {
    /// The word as it is now: `from` is what the screen shows.
    switch: Switch,
    stage: RepeatStage,
}

/// The word before a boundary, to go on with it if the next key is Delete
/// (D95). Holds the state from just before the boundary.
#[derive(Clone, Copy, Debug)]
struct Resume {
    word: Word,
    mode: Mode,
    glued: bool,
    /// The form on screen after the boundary: `Output` or `Raw`.
    shown: Form,
    context: [Option<Lang>; 2],
    determiner: bool,
    after_apostrophe: bool,
}

/// The engine: one word buffer, sentence context and the learned words.
#[derive(Clone, Debug)]
pub struct Engine {
    word: Word,
    mode: Mode,
    /// The current word started right after a gluing boundary.
    glued: bool,
    /// The last key was a boundary that glues the next word (`. _ - / @ (`).
    after_glue: bool,
    /// The nearest certain words in the current sentence, newest first.
    context: [Option<Lang>; 2],
    /// The last word, shown in English and followed by a space, is an
    /// English determiner (`this`, `the`, `my`): the next tie word is
    /// English (D56).
    determiner: bool,
    /// The last boundary was an apostrophe right after a word: `ve` in
    /// `I've` is the end of a contraction (D85).
    after_apostrophe: bool,
    /// The Delete toggle on offer, only right after a boundary.
    toggle: Option<Toggle>,
    /// The last toggled word, for repeating the toggle with Space (D38).
    repeat: Option<Repeat>,
    /// The word a Delete right after the boundary goes back to (D95).
    resume: Option<Resume>,
    /// Learned defaults. Kept across resets.
    learning: Learning,
    /// Whether a toggle counts for learning (D71).
    learns: bool,
    /// Fix words with one wrong key at the space (D84).
    fixes: bool,
    /// Show Vietnamese inside a word (D82).
    live: bool,
    /// The form of the current word on screen: `Output` or `Raw`.
    shown: Form,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub const fn new() -> Self {
        Engine {
            word: Word::new(),
            mode: Mode::Telex,
            glued: false,
            after_glue: false,
            context: [None, None],
            determiner: false,
            after_apostrophe: false,
            toggle: None,
            repeat: None,
            resume: None,
            learning: Learning::new(),
            learns: true,
            fixes: false,
            live: true,
            shown: Form::Raw,
        }
    }

    /// Whether a space fixes a word with one wrong key (`reqyest`, D84). Off
    /// at the start; not for fields that may hold a password.
    pub fn set_fix_typos(&mut self, on: bool) {
        self.fixes = on;
    }

    /// Whether the word is shown in Vietnamese while it is typed (on at the
    /// start) or as its raw keys until the boundary (the D80 experiment; no
    /// app uses it). The text after the boundary is the same, which the tests
    /// check with this switch. Forgets the current word.
    pub fn set_live(&mut self, on: bool) {
        self.reset();
        self.live = on;
    }

    /// A non-boundary key (letter or digit) was typed.
    pub fn feed_key(&mut self, c: char) -> Action {
        self.toggle = None;
        self.repeat = None;
        self.resume = None;
        if self.word.is_empty() {
            self.glued = self.after_glue;
            self.after_glue = false;
            self.mode = self.start_mode();
            self.shown = Form::Raw;
        }
        let old = self.word;
        self.add_key(c);
        if !self.live {
            return Action::PassThrough;
        }
        self.redraw(&old, Some(c))
    }

    /// Picks the form of the word to show and returns the edit that puts it
    /// on screen, where `old` is now shown in form `self.shown`. `key` is the
    /// letter typed; `None` for the Delete key.
    fn redraw(&mut self, old: &Word, key: Option<char>) -> Action {
        if self.mode == Mode::Untracked {
            return Action::PassThrough;
        }
        let form = if self.live && self.mode == Mode::Telex && !self.looks_english() {
            Form::Output
        } else {
            Form::Raw
        };
        let w = self.word;
        let (old_out, new_out) = (old.output(), w.output());
        let was = form_chars(old, old_out.as_chars(), self.shown);
        let now = form_chars(&w, new_out.as_chars(), form);
        let plain = match key {
            Some(c) => now.split_last() == Some((&c, was)),
            None => was.split_last().is_some_and(|(_, rest)| rest == now),
        };
        if plain {
            self.shown = form;
            return Action::PassThrough;
        }
        match edit(was, now) {
            Some((backspaces, text)) => {
                self.shown = form;
                Action::Replace { backspaces, text }
            }
            None => {
                // Never emit partial text (D29): stop touching this word.
                self.mode = Mode::Untracked;
                Action::PassThrough
            }
        }
    }

    /// The keys so far read better as typed than as Telex output (D82). Only
    /// for the screen; the boundary decides the word.
    fn looks_english(&self) -> bool {
        let w = &self.word;
        let raw = w.raw();
        // No Vietnamese word is spelled with w. `wf` still gives ừ at the
        // boundary.
        if matches!(raw.first(), Some('w' | 'W')) {
            return true;
        }
        let mut buf = [0u8; MAX_WORD_LEN];
        let prefix = ascii_word(raw, &mut buf).is_some_and(english::is_english_prefix);
        if w.is_escaped() {
            // `less`, `offi`, `canad`; but `ass` shows "as", as the boundary
            // will. Where the keys were already shown as typed, the second key
            // must not vanish (`pos`, then `poss`; `marr`), unless they are
            // one of the most common English words (`as`, `is`, `has`), which
            // many people type with the escape (D96).
            let kept = || self.shown == Form::Raw && !is_common_english(&raw[..raw.len() - 1]);
            // The same for a third tone key (`posss` after "poss", D98).
            let out = w.output();
            return self.decide(' ', self.determiner).form == Form::Raw
                || (prefix && (!ends_with_escape(w) || kept()))
                || (self.shown == Form::Raw
                    && has_tripled_escape(w)
                    && !is_english_chars(out.as_chars()));
        }
        // Rule 3a: an English word with a split double or two tone keys is
        // English in any context (`data`, `cars`).
        if !w.is_standard_typing() && is_english_chars(raw) {
            return true;
        }
        let out = w.output();
        let out = out.as_chars();
        // No syllable in use starts like this (`corp`, output "cỏp").
        if prefix && !used::can_become(out) {
            return true;
        }
        // Far more often the start of an English word (`lef`, `diff`), or often
        // enough right after English (`mor`, `ther`; D87). A whole English word
        // (`mar`, `bee`) only if a space would give it too.
        if lowercase_is(raw, |p| self.starts_english(p))
            && (!is_english_chars(raw) || self.decide(' ', self.determiner).form == Form::Raw)
        {
            return true;
        }
        // Show what a space would give: at once for an English word (`is`),
        // unless common Vietnamese words are typed through it (`too` in
        // `tooi`, D83); otherwise when nothing longer is ahead.
        ((is_english_chars(raw) && !lowercase_is(raw, used::waits)) || !used::can_grow(out))
            && self.decide(' ', self.determiner).form == Form::Raw
    }

    /// `start`: the lowercase keys so far (D87).
    fn starts_english(&self, start: &str) -> bool {
        let listed = |list: &[&str]| list.binary_search(&start).is_ok();
        listed(&EARLY) || (self.after_english() && listed(&AFTER_ENGLISH))
    }

    /// The words before make a "both common" word English (rule 3d).
    fn after_english(&self) -> bool {
        self.determiner || self.context == [Some(Lang::English); 2]
    }

    /// The mode of a word with no keys yet.
    fn start_mode(&self) -> Mode {
        if self.glued {
            Mode::Literal
        } else {
            Mode::Telex
        }
    }

    /// Adds a key to the word and updates the mode.
    fn add_key(&mut self, c: char) {
        if self.mode == Mode::Untracked {
            return;
        }
        if !self.word.push_key(c) {
            // Over 32 keys: the word can no longer be rewritten exactly.
            self.mode = Mode::Untracked;
        } else if self.mode == Mode::Telex {
            if c.is_numeric() {
                // Rule 0: a word with a digit is code or a number.
                self.mode = Mode::Literal;
            } else if self.cannot_be_vietnamese() {
                self.mode = Mode::NotVietnamese;
            }
        }
    }

    /// A boundary key (space, Enter, Tab, punctuation) was typed. The shell
    /// holds the key back, applies the returned edit, then sends the key
    /// (SPEC section 6, rule 2).
    pub fn feed_boundary(&mut self, b: char) -> Action {
        self.toggle = None;
        let repeat = self.repeat.take();
        self.resume = None;
        let on_screen = self.shown;
        self.shown = Form::Raw;
        // Read by `decide` below for this word; set again at the end.
        let after_determiner = self.determiner;
        self.determiner = false;
        let after_apostrophe = std::mem::take(&mut self.after_apostrophe);
        if self.word.is_empty() && b == ' ' {
            if let Some(Repeat {
                switch,
                stage: RepeatStage::BoundaryGone,
            }) = repeat
            {
                // D38: the user deleted the boundary after a toggle and typed
                // Space. The word is decided again; Delete switches it back.
                self.toggle = self.make_toggle(b, switch);
                self.after_glue = false;
                return Action::PassThrough;
            }
        }
        let had_word = !self.word.is_empty();
        let context = self.context;
        // The form on screen after the boundary.
        let mut form = on_screen;
        let mut action = Action::PassThrough;
        let mut evidence = None;
        // The word is shown in English (unchanged by Telex or restored).
        let mut english_shown = false;
        // What the screen shows for the word once the boundary is applied,
        // if the Delete toggle may switch it: (form shown, learning).
        let mut toggle = None;
        if !self.word.is_empty() {
            match self.mode {
                Mode::Telex => {
                    let d = self.decide(b, after_determiner);
                    evidence = d.evidence;
                    let mut shown = on_screen;
                    let w = self.word;
                    let out = w.output();
                    let old = form_chars(&w, out.as_chars(), on_screen);
                    match edit(old, form_chars(&w, out.as_chars(), d.form)) {
                        // The screen already shows that text.
                        Some((0, text)) if text.is_empty() => shown = d.form,
                        Some((backspaces, text)) => {
                            action = Action::ReplaceThenPass { backspaces, text };
                            shown = d.form;
                        }
                        // Nothing changed on screen; no toggle (D29).
                        None => {}
                    }
                    form = shown;
                    if d.toggle && shown == d.form {
                        toggle = Some((shown, d.learnable));
                    }
                    english_shown = shown == Form::Raw || self.word.output_equals_raw();
                }
                Mode::NotVietnamese => {
                    english_shown = true;
                    if is_english_chars(self.word.raw()) {
                        evidence = Some(Lang::English);
                    }
                    toggle = Some((Form::Raw, false));
                }
                Mode::Literal | Mode::Untracked => {}
            }
        }
        let mut fix = None;
        if self.fixes && b == ' ' {
            if let Some((found, form, edit)) = self.fix_typo(on_screen, after_determiner) {
                action = edit;
                fix = Some((found, form));
                toggle = Some((Form::Fixed, false));
                english_shown = false;
            }
        }
        // Never offer a switch to letters nobody writes (`depité`, D88).
        if fix.is_none()
            && matches!(toggle, Some((Form::Raw, _)))
            && !can_switch_to_output(&self.word)
        {
            toggle = None;
        }
        // Offered after every boundary, Enter and Tab included (SPEC
        // section 4).
        if let Some((shown, learnable)) = toggle {
            let switch = Switch {
                word: self.word,
                from: shown,
                to: match (fix, shown) {
                    (Some((_, form)), _) => form,
                    (None, Form::Raw) => Form::Output,
                    _ => Form::Raw,
                },
                learn: if learnable {
                    Key::from_chars(self.word.raw())
                } else {
                    None
                },
                back: None,
                fix: fix.map(|f| f.0),
            };
            self.toggle = self.make_toggle(b, switch);
        }
        let raw = self.word.raw();
        // An English word stays as it is (`meeting`, not "mêt" after a few
        // Deletes), and so does a word that a toggle may switch.
        if self.live
            && had_word
            && self.toggle.is_none()
            && self.mode != Mode::Untracked
            && matches!(form, Form::Output | Form::Raw)
            && !(form == Form::Raw && is_english_chars(raw))
        {
            self.resume = Some(Resume {
                word: self.word,
                mode: self.mode,
                glued: self.glued,
                shown: form,
                context,
                determiner: after_determiner,
                after_apostrophe,
            });
        }
        self.determiner = english_shown
            && b == ' '
            && (is_determiner(raw) || (after_apostrophe && is_contraction_end(raw)));
        self.after_apostrophe = had_word && is_apostrophe(b);
        self.word.clear();
        self.mode = Mode::Telex;
        if let Some(lang) = evidence {
            self.context = [Some(lang), self.context[0]];
        }
        if ends_sentence(b) {
            self.context = [None, None];
        }
        // `(` glues only right after a word (`foo(bar)`); after a space or at
        // the start it opens a bracket in prose (`Tâm (trưởng phòng)`, D46).
        self.after_glue = is_glue(b) && (b != '(' || had_word);
        action
    }

    /// The Delete (backspace) key was pressed. The returned action replaces
    /// the key: `PassThrough` lets the backspace delete one character.
    ///
    /// Mid-word, it removes the last letter shown and keeps Telex working
    /// (D30, D82). Right after a
    /// boundary that ended a decided word, Delete switches that word to its
    /// other form and keeps the boundary (the Delete toggle); a second Delete
    /// is a normal delete. After any other word it removes the boundary and
    /// goes back into the word (D95).
    pub fn feed_delete(&mut self) -> Action {
        if let Some(t) = self.toggle.take() {
            return self.apply_toggle(t);
        }
        let repeat = self.repeat.take();
        if let Some(r) = self.resume.take() {
            self.word = r.word;
            self.mode = r.mode;
            self.glued = r.glued;
            self.shown = r.shown;
            self.context = r.context;
            self.determiner = r.determiner;
            self.after_apostrophe = r.after_apostrophe;
            self.after_glue = false;
            return Action::PassThrough;
        }
        if let Some(Repeat {
            switch,
            stage: RepeatStage::BoundaryGone,
        }) = repeat
        {
            // A second Delete after a toggle: the user is correcting the word
            // (D95). One Delete alone leaves the form they chose.
            if self.live
                && matches!(switch.from, Form::Output | Form::Raw)
                && !(switch.from == Form::Raw && is_english_chars(switch.word.raw()))
            {
                self.glued = false;
                self.retype_without(switch.word.raw(), 0);
                self.shown = switch.from;
            }
        }
        if self.word.is_empty() {
            self.after_glue = false;
            // The space after a determiner is gone.
            self.determiner = false;
            self.after_apostrophe = false;
            // D38: the Delete right after a toggle removes the boundary;
            // a Space next offers the toggle again.
            if let Some(Repeat {
                switch,
                stage: RepeatStage::Toggled,
            }) = repeat
            {
                self.repeat = Some(Repeat {
                    switch,
                    stage: RepeatStage::BoundaryGone,
                });
            }
            return Action::PassThrough;
        }
        if self.mode != Mode::Untracked {
            let old = self.word;
            let raw = old.raw();
            let out = old.output();
            if self.shown == Form::Output && out.as_chars() != raw {
                if !self.drop_last_letter(&old, out.as_chars()) {
                    // No key can be told to have made that letter: forget the
                    // word, so only keys typed after this are ever touched.
                    self.word.clear();
                    self.mode = Mode::Telex;
                    self.shown = Form::Raw;
                    self.after_glue = false;
                    return Action::PassThrough;
                }
            } else {
                self.retype_without(raw, 1 << (raw.len() - 1));
            }
            let action = self.redraw(&old, None);
            if self.word.is_empty() {
                // The next key starts a word in the same place, so it
                // inherits the glue state.
                self.after_glue = self.glued;
                self.shown = Form::Raw;
            }
            return action;
        }
        Action::PassThrough
    }

    /// Leaves out the fewest keys, the last ones first, so that the output is
    /// `out` minus its last letter: one key for a plain letter, up to four for
    /// a letter with marks (`ế` from `eefs`, D95). False if there are none.
    fn drop_last_letter(&mut self, old: &Word, out: &[char]) -> bool {
        let raw = old.raw();
        let Some((_, target)) = out.split_last() else {
            return false;
        };
        // One key. Without the last letter the tone may belong on another one
        // (`hoàn`, then "hòa").
        for moved in [false, true] {
            for skip in (0..raw.len()).rev() {
                let w = word_without(raw, 1 << skip);
                let new = w.output();
                let same = if moved {
                    w.tone() == old.tone() && same_but_tone(new.as_chars(), target)
                } else {
                    new.as_chars() == target
                };
                if same && self.retype_without(raw, 1 << skip) {
                    return true;
                }
            }
        }
        if raw.len() > MAX_MARKED_KEYS {
            return false;
        }
        (2..=4).any(|n| self.drop_keys(raw, target, raw.len(), n, 0))
    }

    /// Leaves out `n` more keys before `end`, besides those in `skip`, if that
    /// gives `target`.
    fn drop_keys(&mut self, raw: &[char], target: &[char], end: usize, n: u32, skip: u32) -> bool {
        if n == 0 {
            return word_without(raw, skip).output().as_chars() == target
                && self.retype_without(raw, skip);
        }
        (0..end)
            .rev()
            .any(|i| self.drop_keys(raw, target, i, n - 1, skip | 1 << i))
    }

    /// The word becomes `raw` without the keys in `skip`. False if Telex would
    /// leave that word alone.
    fn retype_without(&mut self, raw: &[char], skip: u32) -> bool {
        self.word.clear();
        self.mode = self.start_mode();
        for (i, &c) in raw.iter().enumerate() {
            if skip & (1 << i) == 0 {
                self.add_key(c);
            }
        }
        self.mode == Mode::Telex
    }

    /// Forget the word and the sentence context (mouse click, arrow key,
    /// shortcut, paste, focus or app change; SPEC section 6, rule 1). The
    /// learned words are kept.
    pub fn reset(&mut self) -> Action {
        self.word.clear();
        self.shown = Form::Raw;
        self.mode = Mode::Telex;
        self.glued = false;
        self.after_glue = false;
        self.context = [None, None];
        self.determiner = false;
        self.after_apostrophe = false;
        self.toggle = None;
        self.repeat = None;
        self.resume = None;
        Action::PassThrough
    }

    // ----- smart touch (D74) ----------------------------------------------

    /// Which key a tap near the edge of a key means. `keys[0]` is the key
    /// under the finger, the rest are the keys just across the edge, nearest
    /// first. Returns an index into `keys`: 0, unless `keys[0]` would make a
    /// word that can no longer become Vietnamese or English while another key
    /// still can. Changes nothing; the shell then feeds the chosen key.
    ///
    /// Always 0 for a word's first key, a capital (acronyms), a word Telex
    /// leaves alone (rule 0), and a word that fits neither language already.
    pub fn choose_key(&self, keys: &[char]) -> usize {
        let Some(&touched) = keys.first() else {
            return 0;
        };
        if !matches!(self.mode, Mode::Telex | Mode::NotVietnamese)
            || self.word.is_empty()
            || touched.is_uppercase()
            || !can_grow(&self.word)
            || self.grows_with(touched)
        {
            return 0;
        }
        (1..keys.len())
            .find(|&i| self.grows_with(keys[i]))
            .unwrap_or(0)
    }

    /// Whether the word can still become a word of either language after `c`.
    fn grows_with(&self, c: char) -> bool {
        let mut w = self.word;
        // Over 32 keys nothing is decided: leave the tap alone.
        !w.push_key(c) || can_grow(&w)
    }

    // ----- learned words (not on the typing path) ------------------------

    /// Replaces the learned words, for example with the list the platform
    /// shell saved last time. Invalid entries, duplicates (the last one
    /// wins), entries that would change nothing and entries past
    /// [`crate::MAX_LEARNED`] are dropped. Returns how many words are now
    /// learned. Loading is not reported by [`Engine::learned_changed`].
    pub fn load_learned(&mut self, words: &[LearnedWord]) -> usize {
        // A pending toggle may hold an undo for the old list (D38).
        self.toggle = None;
        self.repeat = None;
        self.learning.load(words)
    }

    /// Whether toggles count for learning, on at the start. Off, a toggle
    /// works the same but teaches nothing: for a field that may hold a
    /// password (D71). Words learned before still apply.
    pub fn set_learning(&mut self, on: bool) {
        self.learns = on;
    }

    /// The learned words, sorted by word.
    pub fn learned(&self) -> &[LearnedWord] {
        self.learning.words()
    }

    /// The whole learned list, once after learning changed it; `None` until
    /// the next change. The shell calls this after each event and saves the
    /// list when it gets one.
    pub fn learned_changed(&mut self) -> Option<&[LearnedWord]> {
        self.learning.take_changed()
    }

    // ----- typing -------------------------------------------------------

    /// The keys are settled as not Vietnamese before the boundary (SPEC
    /// section 4, D3): the output can no longer become a syllable, rule 4c
    /// does not protect it, and the user did not escape a mark with a doubled
    /// key (an escape is kept for rule 4b, D30).
    fn cannot_be_vietnamese(&self) -> bool {
        if self.word.is_escaped() {
            return false;
        }
        let out = self.word.output();
        let out = out.as_chars();
        let mut buf = [0u8; MAX_WORD_LEN];
        let english_prefix =
            ascii_word(self.word.raw(), &mut buf).is_some_and(english::is_english_prefix);
        // A huyền, hỏi or ngã tone on a stop final is never a syllable, but
        // another tone key could still fix it, so only the start of an
        // English word is settled for it (`text`, output "tẽt", D79).
        let dead =
            !can_extend_to_syllable(out) || (english_prefix && has_tone_a_stop_final_forbids(out));
        if !dead {
            return false;
        }
        // Rule 4c protects a Vietnamese typo or abbreviation (`đc`), but not
        // keys that are the start of an English word (`Wei`, output "Ưei",
        // then `ss`; D78). Not on the key that made a split double, because
        // the next key may be the same one to escape it (`oesoo` gives oéo,
        // D44).
        !is_vietnamese_fragment(out) || (!self.split_double_just_made() && english_prefix)
    }

    /// The last key turned the word into one with a split double (`oeso`).
    fn split_double_just_made(&self) -> bool {
        let raw = self.word.raw();
        self.word.has_split_double() && !word_from(raw, raw.len() - 1, None).has_split_double()
    }

    // ----- Delete toggle --------------------------------------------------

    /// The toggle for `switch`, whose word is on screen in form
    /// `switch.from`, followed by boundary `b`. The other form is the Telex
    /// output for the raw keys, and the raw keys for the Telex output or for
    /// a doubled-key escape (D27, D35); a repeat switches back (D38). `None`
    /// if both forms are the same or the edit does not fit in one action.
    fn make_toggle(&self, b: char, switch: Switch) -> Option<Toggle> {
        let w = &switch.word;
        let out = w.output();
        let mut buf = ['\0'; MAX_WORD_KEYS];
        let n = switch.fix.map_or(0, |f| f.text(&mut buf));
        let chars = |f: Form| match f {
            Form::Fixed => &buf[..n],
            f => form_chars(w, out.as_chars(), f),
        };
        let (shown, other) = (chars(switch.from), chars(switch.to));
        if shown == other {
            return None;
        }
        let (backspaces, mut text) = edit(shown, other)?;
        if !text.push_char(b) {
            return None;
        }
        Some(Toggle {
            action: Action::Replace {
                backspaces: backspaces + 1,
                text,
            },
            switch,
            // Called before the boundary updates the context.
            context: if ends_sentence(b) {
                [None, None]
            } else {
                self.context
            },
        })
    }

    /// Switches the last word. The word adds no evidence in either form.
    /// A toggle away from the app's choice counts for learning; a toggle
    /// back to it cancels that count (D32, D38).
    fn apply_toggle(&mut self, t: Toggle) -> Action {
        self.context = t.context;
        // A switched word is no determiner in either form.
        self.determiner = false;
        self.after_apostrophe = false;
        let mut s = t.switch;
        let mut back = None;
        if !self.learns && s.back.is_none() {
            // Not counted now, so toggling back must not count either.
            s.learn = None;
        }
        if let Some(undo) = s.back {
            self.learning.undo(undo);
        } else if let Some(key) = s.learn {
            let reading = if s.to == Form::Output {
                Reading::Vietnamese
            } else {
                Reading::English
            };
            back = Some(self.learning.toggled(key, reading));
        }
        self.repeat = Some(Repeat {
            switch: Switch {
                from: s.to,
                to: s.from,
                back,
                ..s
            },
            stage: RepeatStage::Toggled,
        });
        t.action
    }

    // ----- typing slips (D84) ---------------------------------------------

    /// The fix for the word a space just ended, the form it would have without
    /// it, and the edit that puts the fix on screen.
    fn fix_typo(&self, on_screen: Form, after_determiner: bool) -> Option<(Fix, Form, Action)> {
        let w = &self.word;
        let form = match self.mode {
            Mode::Telex => self.decide(' ', after_determiner).form,
            Mode::NotVietnamese => Form::Raw,
            Mode::Literal | Mode::Untracked => return None,
        };
        // `Larss` is typed that way on purpose.
        if form == Form::RawButLast {
            return None;
        }
        let fix = typo::fix(w)?;
        let mut buf = ['\0'; MAX_WORD_KEYS];
        let n = fix.text(&mut buf);
        let out = w.output();
        let (backspaces, text) = edit(form_chars(w, out.as_chars(), on_screen), &buf[..n])?;
        Some((fix, form, Action::ReplaceThenPass { backspaces, text }))
    }

    // ----- decision -----------------------------------------------------

    /// Rules 1 to 4 for a word ended by boundary `b`. `after_determiner`:
    /// the word before, followed by a space, was an English determiner.
    fn decide(&self, b: char, after_determiner: bool) -> Decision {
        let w = &self.word;
        let out = w.output();
        let out = out.as_chars();
        let raw = w.raw();
        let valid = is_valid_syllable(out);
        let raw_en = is_english_chars(raw);
        let kept = |evidence| Decision {
            form: Form::Output,
            evidence,
            toggle: false,
            learnable: false,
        };

        // An acronym typed in capitals whose Telex output is a rare
        // Vietnamese word (`USA` would give ÚA, `POS` PÓ): English (D50).
        // Three are English in small letters too (`asr`, D97).
        if is_acronym(raw) {
            return Decision {
                form: Form::Raw,
                evidence: Some(Lang::English),
                toggle: !w.output_equals_raw(),
                learnable: false,
            };
        }
        // Before an apostrophe: the first part of an English negative
        // contraction (`isn't`, `doesn't`, `wouldn't`) is English, even though
        // `isn` alone is not a dictionary word (D49).
        if is_apostrophe(b) && is_contraction_stem(raw) {
            return Decision {
                form: Form::Raw,
                evidence: Some(Lang::English),
                toggle: !w.output_equals_raw(),
                learnable: false,
            };
        }
        // Rule 1: Telex changed nothing. An English word counts as English
        // context, unless it is also an everyday Vietnamese word (`con`,
        // `hay`), which is no evidence for either language (D31).
        if w.output_equals_raw() {
            let ev = (raw_en && !(valid && is_common_vietnamese(raw))).then_some(Lang::English);
            return kept(ev);
        }
        // `w` alone is the letter w; Delete gives ư (D82).
        if matches!(raw, ['w' | 'W']) {
            return Decision {
                form: Form::Raw,
                toggle: true,
                ..kept(None)
            };
        }
        // Rule 2: a valid syllable whose keys are not English. Delete switches
        // it only when the keys may be meant as typed: they start with w
        // (`wf`, ừ; D82), nobody writes the syllable (`pos`, pó), they are a
        // listed acronym (`usa`, úa; D94; `sar`, sả; D97), or one tone key
        // replaced another (`vars`, vá; D97).
        let starts_with_w = matches!(raw.first(), Some('w' | 'W'));
        if valid && !raw_en {
            return Decision {
                toggle: starts_with_w
                    || typo::nobody_writes(out)
                    || in_sorted_list(raw, &ACRONYMS)
                    || in_sorted_list(raw, &DELETE_ACRONYMS)
                    || changed_tone(w),
                ..kept(w.has_vietnamese_mark().then_some(Lang::Vietnamese))
            };
        }
        // Rule 3: tie word. Evidence only when the word is English whatever
        // the context (3a, 3c): a context call (3d) never spreads (D46).
        if valid {
            let (reading, learnable, evidence) = self.decide_tie(b, after_determiner);
            return Decision {
                form: if reading == Reading::English {
                    Form::Raw
                } else {
                    Form::Output
                },
                evidence,
                toggle: true,
                learnable,
            };
        }
        // Rule 4a: not a syllable, keys are English.
        if raw_en {
            return Decision {
                form: Form::Raw,
                evidence: Some(Lang::English),
                toggle: true,
                learnable: false,
            };
        }
        // Rule 4b: doubled-key escape. The toggle brings the raw keys back
        // (D27). At the end of the word the result is the raw keys without
        // the extra key, whether or not that is an English word (`Larss`
        // gives `Lars`, `ww` gives `w`; D35).
        if ends_with_escape(w) {
            return Decision {
                form: Form::RawButLast,
                toggle: true,
                ..kept(None)
            };
        }
        // Inside the word, the output is kept only when it is an English
        // word (`Tonssa` stays as typed by rule 4d), or when the tone key was
        // typed a third time: each key after the escape adds one letter
        // (`sesss` gives `sess`, D98).
        if (has_doubled_tone_key(raw) && is_english_chars(out)) || has_tripled_escape(w) {
            return Decision {
                toggle: true,
                ..kept(None)
            };
        }
        // Rule 4c: Vietnamese abbreviation or typo (`đc`). Delete switches it
        // (`Howard`, "Hởad"), but not with a đ, the letter of Vietnamese
        // abbreviations (D94).
        if protected_fragment(w, out) {
            return Decision {
                toggle: !out.iter().any(|c| matches!(c, 'đ' | 'Đ')),
                ..kept(Some(Lang::Vietnamese))
            };
        }
        // Rule 4d: names and unknown foreign words.
        Decision {
            form: Form::Raw,
            evidence: None,
            toggle: true,
            learnable: false,
        }
    }

    /// Rule 3a to 3d for a tie word. Also returns whether the word reached
    /// rule 3c, where learning applies (D32), and the word's evidence: English
    /// when rule 3a or 3c made it English without looking at the context and
    /// the user has not taught the app this word (D46).
    fn decide_tie(&self, b: char, after_determiner: bool) -> (Reading, bool, Option<Lang>) {
        // 3a: split double or two tone keys.
        if !self.word.is_standard_typing() {
            return (Reading::English, false, Some(Lang::English));
        }
        // 3b: a boundary that is not whitespace or sentence punctuation.
        if !b.is_whitespace() && !is_sentence_punctuation(b) {
            return (Reading::English, false, None);
        }
        // A learned word is "both common" with the learned default.
        let learned = Key::from_chars(self.word.raw()).and_then(|k| self.learning.get(&k));
        let default = match learned {
            Some(r) => r,
            None => {
                // 3c: rare Vietnamese reading, or not in the table at all.
                let mut buf = [0u8; MAX_WORD_LEN];
                let entry = ascii_word(self.word.raw(), &mut buf).and_then(tie::lookup);
                match entry {
                    Some(e) if e.class == TieClass::BothCommon => e.default,
                    _ => return (Reading::English, true, Some(Lang::English)),
                }
            }
        };
        // 3d: both readings common. Right after an English determiner
        // (`this car`, `the max`), English: Vietnamese puts no English
        // determiner before a word (D56). Otherwise the nearest certain
        // words decide.
        if after_determiner {
            return (Reading::English, true, None);
        }
        let reading = match self.context {
            [Some(Lang::Vietnamese), _] => Reading::Vietnamese,
            [Some(Lang::English), Some(Lang::English)] => {
                // `sex` stays sẽ, unless the user taught English (D73).
                let mut buf = [0u8; MAX_WORD_LEN];
                let vietnamese_first = default == Reading::Vietnamese
                    && ascii_word(self.word.raw(), &mut buf).is_some_and(tie::is_vietnamese_first);
                if vietnamese_first {
                    Reading::Vietnamese
                } else {
                    Reading::English
                }
            }
            _ => default,
        };
        (reading, true, None)
    }
}

// ----- helpers ------------------------------------------------------------

/// Delete may switch a word shown as its keys to its Telex output: a real
/// syllable (`last`, lát), an English word typed with a doubled last key
/// (`off`, of), or, for keys that are no English word, a word in chat or
/// place-name spelling (`zif`, zì; `kuar`, kủa; `Buks`, Búk). D88, D89, D91.
fn can_switch_to_output(w: &Word) -> bool {
    let out = w.output();
    let out = out.as_chars();
    is_valid_syllable(out)
        || (ends_with_escape(w) && is_english_chars(out))
        || (!is_english_chars(w.raw())
            && w.is_standard_typing()
            && !w.is_escaped()
            && !has_tone_key_before_vowel(w.raw())
            && reads_as_word(out))
}

/// A tone key between two vowels, as in many foreign names (`Fuji`, `Jose`,
/// `Kofi`). Chat Vietnamese has the tone key after the vowels (D91).
fn has_tone_key_before_vowel(raw: &[char]) -> bool {
    let vowel = |c: char| matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y');
    let tone = |c: char| matches!(c.to_ascii_lowercase(), 's' | 'f' | 'r' | 'x' | 'j');
    raw.windows(3)
        .any(|k| vowel(k[0]) && tone(k[1]) && vowel(k[2]))
}

/// `out` is a syllable in use once its foreign first consonant is written the
/// Vietnamese way: `zì` (dì), `kủa` (của); or the place name Búk (Krông Búk).
/// D89, D91.
fn reads_as_word(out: &[char]) -> bool {
    const ONSETS: [(char, &[char]); 6] = [
        ('z', &['d']),
        ('f', &['p', 'h']),
        ('j', &['g', 'i']),
        ('j', &['c', 'h']),
        ('w', &['q', 'u']),
        ('k', &['c']),
    ];
    let Some((first, rest)) = out.split_first() else {
        return false;
    };
    matches!(out, ['b' | 'B', 'ú' | 'Ú', 'k' | 'K'])
        || ONSETS
            .iter()
            .filter(|(c, _)| first.eq_ignore_ascii_case(c))
            .any(|(_, onset)| {
                let mut buf = ['\0'; MAX_WORD_KEYS + 2];
                let n = onset.len() + rest.len();
                buf[..onset.len()].copy_from_slice(onset);
                buf[onset.len()..n].copy_from_slice(rest);
                used::position(&buf[..n]).is_some()
            })
}

/// The word's keys are the start of an English word, its output can still
/// become a syllable, it is an abbreviation with no vowel (`đc`, `đk`), or
/// the user escaped a mark with a doubled key (D74).
fn can_grow(w: &Word) -> bool {
    let out = w.output();
    let out = out.as_chars();
    let mut buf = [0u8; MAX_WORD_LEN];
    w.is_escaped()
        || can_extend_to_syllable(out)
        || (is_vietnamese_fragment(out) && vowel_group_count(out) == 0)
        || ascii_word(w.raw(), &mut buf).is_some_and(english::is_english_prefix)
}

/// The edit that turns `old` into `new`: backspaces for the differing tail of
/// `old`, then the tail of `new`. `None` if the text does not fit.
fn edit(old: &[char], new: &[char]) -> Option<(usize, ActionText)> {
    let common = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let mut text = ActionText::new();
    for &c in &new[common..] {
        if !text.push_char(c) {
            return None;
        }
    }
    Some((old.len() - common, text))
}

/// A word built from `raw[..len]`, leaving out the key at `skip`.
fn word_from(raw: &[char], len: usize, skip: Option<usize>) -> Word {
    let mut w = Word::new();
    for (i, &c) in raw[..len].iter().enumerate() {
        if Some(i) != skip {
            w.push_key(c);
        }
    }
    w
}

/// Writes `chars` into `buf` if they are all ASCII letters and fit.
fn ascii_word<'a>(chars: &[char], buf: &'a mut [u8; MAX_WORD_LEN]) -> Option<&'a str> {
    if chars.is_empty() || chars.len() > MAX_WORD_LEN {
        return None;
    }
    for (d, &c) in buf.iter_mut().zip(chars) {
        if !c.is_ascii_alphabetic() {
            return None;
        }
        *d = c as u8;
    }
    std::str::from_utf8(&buf[..chars.len()]).ok()
}

/// Unmarked Vietnamese syllables that are also English dictionary words and
/// are common in Vietnamese text. Typed as they are, they are no evidence for
/// either language (rule 3d, D31). Hand-picked for this project from the 130
/// dictionary words that are unmarked valid syllables. Sorted, lowercase.
const COMMON_VIETNAMESE: [&str; 53] = [
    "an", "ban", "bang", "bay", "bung", "cam", "can", "chi", "con", "do", "dung", "em", "gang",
    "gay", "ham", "hang", "hay", "hem", "hen", "ho", "hung", "in", "lay", "long", "lung", "ma",
    "may", "men", "mi", "nan", "nay", "no", "non", "pin", "qua", "quay", "rang", "ray", "run",
    "rung", "sang", "say", "so", "son", "song", "sum", "sung", "tan", "tang", "than", "tin", "to",
    "van",
];

fn is_common_vietnamese(raw: &[char]) -> bool {
    in_sorted_list(raw, &COMMON_VIETNAMESE)
}

/// English determiners, and the words that come before `been` (D85), that make
/// the next tie word English when they are shown in English and followed by a
/// space (D56). `a` and `an` are left out:
/// `a` is short for "anh" in Vietnamese chat (`a car ngayf`, anh cả ngày) and
/// `an` is an everyday Vietnamese word. Sorted, lowercase.
const DETERMINERS: [&str; 19] = [
    "each", "every", "had", "has", "have", "having", "her", "his", "its", "my", "never", "our",
    "that", "the", "their", "these", "this", "those", "your",
];

fn is_determiner(raw: &[char]) -> bool {
    in_sorted_list(raw, &DETERMINERS)
}

/// What follows the apostrophe of an English contraction or possessive
/// (`I've`, `it's`, `haven't`), D85. Sorted, lowercase.
const CONTRACTION_ENDS: [&str; 7] = ["d", "ll", "m", "re", "s", "t", "ve"];

fn is_contraction_end(raw: &[char]) -> bool {
    in_sorted_list(raw, &CONTRACTION_ENDS)
}

/// The part before the apostrophe of English negative contractions (`isn`
/// in `isn't`), D49. Sorted, lowercase. Stems that are dictionary words
/// (`can`, `won`, `don`) are listed too, so all of them behave the same.
const CONTRACTION_STEMS: [&str; 22] = [
    "ain", "aren", "can", "couldn", "daren", "didn", "doesn", "don", "hadn", "hasn", "haven",
    "isn", "mightn", "mustn", "needn", "oughtn", "shan", "shouldn", "wasn", "weren", "won",
    "wouldn",
];

/// Acronyms typed in capitals (two or more letters, all capitals) that
/// Telex turns into a valid syllable whose Vietnamese reading is rare in
/// capitals, D50. Acronyms that are common Vietnamese words in capitals
/// (`COS` CÓ, `LAS` LÁ, `NOS` NÓ, `MAS` MÁ, `BOS` BÓ) are left out on purpose.
/// Sorted, lowercase.
pub const ACRONYMS: [&str; 24] = [
    "ar", "asr", "awb", "ddp", "eos", "eow", "er", "gaap", "ias", "ifrs", "irs", "isr", "oos",
    "os", "pos", "posix", "pow", "roas", "ros", "sas", "sos", "sow", "sox", "usa",
];

/// The acronyms that are English in any case: two tone keys, and no other
/// reason to type them than correcting the tone of ả, í or ỉ (D97). Sorted.
const ANY_CASE_ACRONYMS: [&str; 3] = ["asr", "irs", "isr"];

/// Acronyms that stay Vietnamese at the boundary (`sar`, sả) but that Delete
/// switches back to the keys (D97). Acronyms that spell common words (`cos`
/// có, `las` lá, `bos` bó) are left out: Delete after those removes the
/// space. Sorted, lowercase.
const DELETE_ACRONYMS: [&str; 10] = [
    "asp", "dex", "eps", "mis", "mos", "nas", "nes", "sar", "usp", "vas",
];

/// `raw` is all capitals and in [`ACRONYMS`], or in [`ANY_CASE_ACRONYMS`].
pub fn is_acronym(raw: &[char]) -> bool {
    (raw.len() >= 2 && raw.iter().all(|c| c.is_ascii_uppercase()) && in_sorted_list(raw, &ACRONYMS))
        || in_sorted_list(raw, &ANY_CASE_ACRONYMS)
}

/// One tone key replaced another (`vars`: vả, then vá). Not after `z`, which
/// takes a tone away on purpose (`cosz`, co).
fn changed_tone(w: &Word) -> bool {
    w.tone_key_count() >= 2 && !w.raw().iter().any(|c| matches!(c, 'z' | 'Z'))
}

fn is_contraction_stem(raw: &[char]) -> bool {
    in_sorted_list(raw, &CONTRACTION_STEMS)
}

/// An apostrophe boundary: the typewriter one, or the curly one some apps
/// put in its place.
fn is_apostrophe(b: char) -> bool {
    matches!(b, '\'' | '’')
}

/// `raw`, lowercased, is in `list` (sorted, lowercase ASCII).
fn in_sorted_list(raw: &[char], list: &[&str]) -> bool {
    lowercase_is(raw, |word| list.binary_search(&word).is_ok())
}

/// `f` of `raw` in lowercase; false if it is not a word of ASCII letters.
fn lowercase_is(raw: &[char], f: impl Fn(&str) -> bool) -> bool {
    let mut buf = [0u8; MAX_WORD_LEN];
    if ascii_word(raw, &mut buf).is_none() {
        return false;
    }
    buf.make_ascii_lowercase();
    std::str::from_utf8(&buf[..raw.len()]).is_ok_and(f)
}

fn is_english_chars(chars: &[char]) -> bool {
    let mut buf = [0u8; MAX_WORD_LEN];
    ascii_word(chars, &mut buf).is_some_and(english::is_english)
}

/// One of the most common English words (the first frequency bucket).
fn is_common_english(chars: &[char]) -> bool {
    let mut buf = [0u8; MAX_WORD_LEN];
    ascii_word(chars, &mut buf).and_then(english::frequency_bucket) == Some(1)
}

/// The word typed with `raw` without the keys in `skip` (one bit per key).
fn word_without(raw: &[char], skip: u32) -> Word {
    let mut w = Word::new();
    for (i, &c) in raw.iter().enumerate() {
        if skip & (1 << i) == 0 {
            w.push_key(c);
        }
    }
    w
}

/// The same letters, with the tone on any of them.
fn same_but_tone(a: &[char], b: &[char]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(&x, &y)| without_tone(x) == without_tone(y))
}

/// The text of `w`, whose Telex output is `out`, in form `form`.
fn form_chars<'a>(w: &'a Word, out: &'a [char], form: Form) -> &'a [char] {
    let raw = w.raw();
    match form {
        Form::Output => out,
        // `Fixed` is another word: `make_toggle` never asks for it here.
        Form::Raw | Form::Fixed => raw,
        Form::RawButLast => &raw[..raw.len().saturating_sub(1)],
    }
}

/// Rule 4c test at the boundary: a Vietnamese-only letter and at most one
/// vowel group (`đc`), but not when a mark came from a split double (`Sarah`
/// gives `Sẩh`): that is the typing of an English name, not of Vietnamese
/// (D44). `cannot_be_vietnamese` keeps using the plain test, because a split
/// double is often a step on the way to a doubled-key escape (`boeoo`).
fn protected_fragment(w: &Word, out: &[char]) -> bool {
    is_vietnamese_fragment(out) && !w.has_split_double()
}

/// Rule 4b at the end of the word (D35): the last two keys are the same tone
/// key or `w`, the last key cancelled a mark (it caused the escape), and the
/// output has no Vietnamese mark that the raw keys would lose (`ddass` gives
/// đas by rule 4c, not `ddas`). `www` is not one: its escape came earlier.
fn ends_with_escape(w: &Word) -> bool {
    let raw = w.raw();
    let n = raw.len();
    if n < 2 || !w.is_escaped() || w.has_vietnamese_mark() {
        return false;
    }
    let a = raw[n - 2].to_ascii_lowercase();
    a == raw[n - 1].to_ascii_lowercase()
        && matches!(a, 's' | 'f' | 'r' | 'x' | 'j' | 'w')
        && !word_from(raw, n - 1, None).is_escaped()
}

/// A tone key cancelled its own mark and was then typed again (`sesss`), D98.
/// Not when the output has a Vietnamese mark (rule 4c), and not for `www`.
fn has_tripled_escape(w: &Word) -> bool {
    let raw = w.raw();
    if !w.is_escaped() || w.has_vietnamese_mark() {
        return false;
    }
    // The escape is the first place where the word becomes escaped.
    let Some(n) = (2..raw.len()).find(|&n| word_from(raw, n, None).is_escaped()) else {
        return false;
    };
    let key = raw[n - 1].to_ascii_lowercase();
    matches!(key, 's' | 'f' | 'r' | 'x' | 'j')
        && raw[n - 2].eq_ignore_ascii_case(&key)
        && raw[n].eq_ignore_ascii_case(&key)
}

/// Two identical tone keys in a row (`ss`, `ff`, `rr`, `xx`, `jj`), rule 4b.
fn has_doubled_tone_key(raw: &[char]) -> bool {
    raw.windows(2).any(|p| {
        let a = p[0].to_ascii_lowercase();
        a == p[1].to_ascii_lowercase() && matches!(a, 's' | 'f' | 'r' | 'x' | 'j')
    })
}

/// Punctuation that may end a clause or sentence (rule 3b, D30).
fn is_sentence_punctuation(b: char) -> bool {
    matches!(
        b,
        '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']' | '}' | '"' | '”' | '…'
    )
}

/// Boundaries that end a sentence and clear the context (D30).
fn ends_sentence(b: char) -> bool {
    matches!(b, '.' | '!' | '?' | '…' | '\n' | '\r')
}

/// Boundaries after which a word typed with no space is code, a path, a URL
/// or an email (rule 0).
fn is_glue(b: char) -> bool {
    matches!(b, '.' | '_' | '-' | '/' | '@' | '(')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_never_emits_partial_text() {
        let old: [char; 0] = [];
        let long = ['ệ'; MAX_ACTION_BYTES / 3 + 1];
        assert!(edit(&old, &long).is_none());
        let fits = ['ệ'; MAX_ACTION_BYTES / 3];
        assert_eq!(edit(&old, &fits).unwrap().0, 0);
    }

    #[test]
    fn edit_keeps_the_common_prefix() {
        let old: Vec<char> = "mêti".chars().collect();
        let new: Vec<char> = "meeti".chars().collect();
        let (n, t) = edit(&old, &new).unwrap();
        assert_eq!(n, 3);
        assert_eq!(t.as_str(), "eeti");
    }

    #[test]
    fn common_vietnamese_list_is_sorted_english_and_unmarked_syllables() {
        assert!(COMMON_VIETNAMESE.windows(2).all(|p| p[0] < p[1]));
        assert!(DETERMINERS.windows(2).all(|p| p[0] < p[1]));
        for w in COMMON_VIETNAMESE {
            let c: Vec<char> = w.chars().collect();
            assert!(english::is_english(w), "{w}");
            assert!(is_valid_syllable(&c), "{w}");
            assert!(crate::telex::Word::from_keys(w).output_equals_raw(), "{w}");
        }
        let k = |s: &str| is_common_vietnamese(&s.chars().collect::<Vec<_>>());
        assert!(k("Con") && k("HAY") && !k("a") && !k("I") && !k("need"));
    }

    #[test]
    fn acronyms_are_sorted_and_match_the_right_case() {
        assert!(ACRONYMS.windows(2).all(|p| p[0] < p[1]));
        assert!(DELETE_ACRONYMS.windows(2).all(|p| p[0] < p[1]));
        assert!(ANY_CASE_ACRONYMS.windows(2).all(|p| p[0] < p[1]));
        assert!(ANY_CASE_ACRONYMS.iter().all(|a| ACRONYMS.contains(a)));
        let k = |s: &str| is_acronym(&s.chars().collect::<Vec<_>>());
        assert!(k("USA") && k("POS") && !k("usa") && !k("Usa") && !k("COS") && !k("U"));
        assert!(k("asr") && k("Asr") && k("ASR") && !k("sar") && !k("SAR"));
    }

    #[test]
    fn contraction_stems_are_sorted_and_lowercase() {
        assert!(CONTRACTION_STEMS.windows(2).all(|p| p[0] < p[1]));
        assert!(CONTRACTION_STEMS
            .iter()
            .all(|w| w.bytes().all(|c| c.is_ascii_lowercase())));
        let k = |s: &str| is_contraction_stem(&s.chars().collect::<Vec<_>>());
        assert!(k("isn") && k("Doesn") && !k("is") && !k("does"));
    }

    #[test]
    fn doubled_tone_key() {
        let k = |s: &str| has_doubled_tone_key(&s.chars().collect::<Vec<_>>());
        assert!(k("ass"));
        assert!(k("oFf"));
        assert!(!k("aaa"));
        assert!(!k("asas"));
    }
}
