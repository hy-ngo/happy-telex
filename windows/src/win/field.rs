//! Asks UI Automation about the focused field (SPEC 6, rules 2, 3 and 7).
//!
//! All questions run on one helper thread. Windows does not allow such calls
//! from inside a keyboard hook, and an app that hangs must not hold the
//! user's key: the hook thread waits only for a short time and then goes on
//! without an answer. Text that is read is compared and dropped; it is never
//! kept, logged or sent.

use happy_telex_windows::logic::focus::{ElementId, FocusSnapshot};
use happy_telex_windows::logic::session::Field;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};
use windows::core::{Interface, Result};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::System::Ole::{
    SafeArrayAccessData, SafeArrayDestroy, SafeArrayGetLBound, SafeArrayGetUBound,
    SafeArrayUnaccessData,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation8, IUIAutomation, IUIAutomation2, IUIAutomationElement, IUIAutomationTextPattern,
    TextPatternRangeEndpoint_End, TextPatternRangeEndpoint_Start, TextUnit_Character,
    UIA_TextPatternId,
};

/// Longest wait for an answer before a toggle.
const TOGGLE_WAIT: Duration = Duration::from_millis(100);
/// Longest wait before a correction in an address bar.
const SUGGESTION_WAIT: Duration = Duration::from_millis(50);
/// How long a new field may stay unknown before typing starts in it.
const PASSWORD_WAIT: Duration = Duration::from_millis(300);

enum Question {
    /// Is the focused field a password field? The answer goes to
    /// `PASSWORD`, tagged with this number.
    Password(u64),
    Focused(Sender<ElementId>, Instant),
    /// Sent again while the text differs, until the time is up.
    Snapshot(String, Sender<FocusSnapshot>, Instant),
    Suggestion(Sender<bool>, Instant),
}

/// Latest answer: question number times 2, plus 1 for a password field.
static PASSWORD: AtomicU64 = AtomicU64::new(0);

/// The hook thread's side.
pub struct FieldClient {
    tx: Sender<Question>,
    /// Number of the latest password question, and when focus moved.
    asked: u64,
    moved: Instant,
    /// The latest question that focus moved for; older answers do not count.
    moved_question: u64,
    /// What was known about the field when focus left it, while waiting for
    /// a newer answer after it came straight back.
    held: Option<bool>,
    /// The program in front has inline autocomplete (D52).
    pub may_suggest: bool,
}

impl FieldClient {
    pub fn start() -> Self {
        let (tx, rx) = channel();
        std::thread::spawn(move || helper(rx));
        FieldClient {
            tx,
            asked: 0,
            moved: Instant::now(),
            moved_question: 1,
            held: None,
            may_suggest: false,
        }
    }

    /// Focus moved: nothing is known about the new field yet.
    pub fn focus_moved(&mut self) {
        self.check_again();
        self.moved_question = self.asked;
        self.moved = Instant::now();
        self.held = None;
    }

    /// Focus left a field whose state was `was_password` and may come
    /// straight back, or did: that stands until a new answer comes.
    pub fn focus_unsure(&mut self, was_password: bool) {
        self.focus_moved();
        self.held = Some(was_password);
    }

    /// Focus did not come back: what was known does not count any more.
    pub fn focus_gone(&mut self) {
        self.held = None;
    }

    /// Focus may have moved without Windows saying so (a click, Tab). The
    /// last answer stands until the new one comes.
    pub fn check_again(&mut self) {
        self.asked += 1;
        let _ = self.tx.send(Question::Password(self.asked));
    }

    /// Whether to stay out of the field: it is a password field, or it was
    /// entered a moment ago and the app has not answered yet. An app that
    /// never answers gets Telex (D67).
    pub fn is_password(&self) -> bool {
        let answer = PASSWORD.load(Ordering::SeqCst);
        if answer / 2 >= self.moved_question {
            answer % 2 == 1
        } else if let Some(was_password) = self.held {
            was_password
        } else {
            self.moved.elapsed() < PASSWORD_WAIT
        }
    }

    fn ask<T>(
        &self,
        wait: Duration,
        question: impl FnOnce(Sender<T>, Instant) -> Question,
    ) -> Option<T> {
        let (tx, rx) = channel();
        self.tx.send(question(tx, Instant::now() + wait)).ok()?;
        rx.recv_timeout(wait).ok()
    }
}

impl Field for FieldClient {
    fn focused(&mut self) -> Option<ElementId> {
        self.ask(TOGGLE_WAIT, Question::Focused)
    }

    fn snapshot(&mut self, expected: &str) -> Option<FocusSnapshot> {
        let until = Instant::now() + TOGGLE_WAIT;
        let (tx, rx) = channel();
        let question = Question::Snapshot(expected.to_owned(), tx, until);
        self.tx.send(question).ok()?;
        // The latest answer counts; the helper stops when one is final.
        let mut last: Option<FocusSnapshot> = None;
        while let Ok(s) = rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            // Lengths only, and not in the build users get.
            #[cfg(feature = "test-input")]
            eprintln!(
                "NOTE  text before the caret: {:?} of {} characters, same {}, selected {:?}",
                s.before_caret.as_ref().map(|t| t.chars().count()),
                expected.chars().count(),
                s.before_caret.as_deref() == Some(expected),
                s.selected
            );
            last = Some(s);
        }
        last
    }

    fn suggestion_selected(&mut self) -> bool {
        self.may_suggest && self.ask(SUGGESTION_WAIT, Question::Suggestion) == Some(true)
    }
}

fn helper(questions: Receiver<Question>) {
    // SAFETY: first COM call on this thread; the thread lives as long as the
    // app, so COM is never shut down.
    let automation: IUIAutomation = unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        match CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER) {
            Ok(a) => a,
            // No UI Automation: every question goes unanswered.
            Err(_) => return,
        }
    };
    if let Ok(a) = automation.cast::<IUIAutomation2>() {
        // SAFETY: plain setters on a live object.
        unsafe {
            let _ = a.SetConnectionTimeout(200);
            let _ = a.SetTransactionTimeout(200);
        }
    }
    for question in questions {
        // Nobody waits for a late answer any more.
        let late = |until: Instant| Instant::now() >= until;
        match question {
            Question::Password(number) => {
                if let Ok(yes) = is_password(&automation) {
                    PASSWORD.store(number * 2 + u64::from(yes), Ordering::SeqCst);
                }
            }
            Question::Focused(tx, until) if !late(until) => {
                if let Ok(id) = focused(&automation).and_then(|e| element_id(&e)) {
                    let _ = tx.send(id);
                }
            }
            Question::Snapshot(expected, tx, until) => {
                let tail = expected.chars().count();
                while !late(until) {
                    let Ok(s) = snapshot(&automation, tail) else {
                        break;
                    };
                    // No text, or an empty answer, will not get better.
                    let shows_other_text = s
                        .before_caret
                        .as_ref()
                        .is_some_and(|t| !t.is_empty() && *t != expected);
                    if tx.send(s).is_err() || !shows_other_text {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
            Question::Suggestion(tx, until) if !late(until) => {
                let _ = tx.send(suggestion_selected(&automation).unwrap_or(false));
            }
            _ => {}
        }
    }
}

fn focused(a: &IUIAutomation) -> Result<IUIAutomationElement> {
    // SAFETY: a call on a live object.
    unsafe { a.GetFocusedElement() }
}

fn is_password(a: &IUIAutomation) -> Result<bool> {
    // SAFETY: a call on a live object.
    Ok(unsafe { focused(a)?.CurrentIsPassword()? }.as_bool())
}

fn element_id(element: &IUIAutomationElement) -> Result<ElementId> {
    // SAFETY: the array is read within its bounds while locked, and
    // destroyed once. UI Automation documents it as an array of 32-bit
    // integers.
    unsafe {
        let array = element.GetRuntimeId()?;
        let read = || -> Result<ElementId> {
            let low = SafeArrayGetLBound(array, 1)?;
            let high = SafeArrayGetUBound(array, 1)?;
            let mut data = std::ptr::null_mut();
            SafeArrayAccessData(array, &mut data)?;
            let len = (high - low + 1).max(0) as usize;
            let id = std::slice::from_raw_parts(data.cast::<i32>(), len).to_vec();
            SafeArrayUnaccessData(array)?;
            Ok(id)
        };
        let id = read();
        let _ = SafeArrayDestroy(array);
        id
    }
}

fn snapshot(a: &IUIAutomation, tail: usize) -> Result<FocusSnapshot> {
    let element = focused(a)?;
    let mut out = FocusSnapshot {
        element: element_id(&element).ok(),
        ..FocusSnapshot::default()
    };
    // Each missing answer stays None.
    let _ = read_caret(&element, tail, &mut out);
    Ok(out)
}

fn read_caret(element: &IUIAutomationElement, tail: usize, out: &mut FocusSnapshot) -> Result<()> {
    // SAFETY: calls on live objects.
    unsafe {
        let pattern: IUIAutomationTextPattern = element.GetCurrentPatternAs(UIA_TextPatternId)?;
        let selection = pattern.GetSelection()?;
        if selection.Length()? != 1 {
            return Ok(());
        }
        let caret = selection.GetElement(0)?;
        let selected = caret.CompareEndpoints(
            TextPatternRangeEndpoint_Start,
            &caret,
            TextPatternRangeEndpoint_End,
        )? != 0;
        out.selected = Some(selected);
        if !selected {
            caret.MoveEndpointByUnit(
                TextPatternRangeEndpoint_Start,
                TextUnit_Character,
                -(tail as i32),
            )?;
            let text = String::from_utf16_lossy(&caret.GetText(-1)?);
            out.before_caret = Some(text.replace("\r\n", "\n").replace('\r', "\n"));
        }
    }
    Ok(())
}

/// D52. Reads positions only, not the text.
fn suggestion_selected(a: &IUIAutomation) -> Result<bool> {
    // SAFETY: calls on live objects.
    unsafe {
        let pattern: IUIAutomationTextPattern =
            focused(a)?.GetCurrentPatternAs(UIA_TextPatternId)?;
        let selection = pattern.GetSelection()?;
        if selection.Length()? != 1 {
            return Ok(false);
        }
        let range = selection.GetElement(0)?;
        let empty = range.CompareEndpoints(
            TextPatternRangeEndpoint_Start,
            &range,
            TextPatternRangeEndpoint_End,
        )? == 0;
        let at_end = range.CompareEndpoints(
            TextPatternRangeEndpoint_End,
            &pattern.DocumentRange()?,
            TextPatternRangeEndpoint_End,
        )? == 0;
        Ok(!empty && at_end)
    }
}
