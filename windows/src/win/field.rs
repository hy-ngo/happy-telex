//! Asks UI Automation about the focused field (SPEC 6, rules 2, 3 and 7).
//!
//! All questions run on one helper thread. Windows does not allow such calls
//! from inside a keyboard hook, and an app that hangs must not hold the
//! user's key: the hook thread waits only for a short time and then goes on
//! without an answer. Text that is read is compared and dropped; it is never
//! kept, logged or sent.

use happy_telex_windows::logic::focus::{ElementId, FocusSnapshot};
use happy_telex_windows::logic::session::Field;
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
enum Question {
    Focused(Sender<ElementId>, Instant),
    Snapshot(usize, Sender<FocusSnapshot>, Instant),
    Suggestion(Sender<bool>, Instant),
}

/// The hook thread's side.
pub struct FieldClient {
    tx: Sender<Question>,
    /// The program in front has inline autocomplete (D52).
    pub may_suggest: bool,
}

impl FieldClient {
    pub fn start() -> Self {
        let (tx, rx) = channel();
        std::thread::spawn(move || helper(rx));
        FieldClient {
            tx,
            may_suggest: false,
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

    fn snapshot(&mut self, tail: usize) -> Option<FocusSnapshot> {
        self.ask(TOGGLE_WAIT, |tx, until| Question::Snapshot(tail, tx, until))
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
            Question::Focused(tx, until) if !late(until) => {
                if let Ok(id) = focused(&automation).and_then(|e| element_id(&e)) {
                    let _ = tx.send(id);
                }
            }
            Question::Snapshot(tail, tx, until) if !late(until) => {
                if let Ok(s) = snapshot(&automation, tail) {
                    // For the e2e log: what kind of answer, never the text.
                    #[cfg(feature = "test-input")]
                    eprintln!(
                        "NOTE  before a toggle: asked {tail}, got {:?}, selected {:?}, password {:?}, no-break space at the end {:?}",
                        s.before_caret.as_ref().map(|t| t.chars().count()),
                        s.selected,
                        s.password,
                        s.before_caret.as_ref().map(|t| t.ends_with('\u{a0}')),
                    );
                    let _ = tx.send(s);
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
        // SAFETY: a call on a live object.
        password: unsafe { element.CurrentIsPassword() }
            .ok()
            .map(|yes| yes.as_bool()),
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
