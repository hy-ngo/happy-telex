//! The two settings files, in `%LOCALAPPDATA%\Happy Telex` (D37, D68): the
//! learned words and the user's changes to the excluded programs. Nothing
//! else is ever written.

use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Sender};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

pub const LEARNED: &str = "learned-words.json";
pub const EXCLUDED: &str = "excluded-apps.json";

fn folder() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty())?;
    Some(PathBuf::from(base).join("Happy Telex"))
}

/// The file's text, or an empty string when there is none.
pub fn load(name: &str) -> String {
    folder()
        .and_then(|f| std::fs::read_to_string(f.join(name)).ok())
        .unwrap_or_default()
}

/// Writes to a temporary file and swaps it in, so a crash never leaves half
/// a file.
fn write(name: &str, text: &str) -> io::Result<()> {
    let folder = folder().ok_or(io::ErrorKind::NotFound)?;
    std::fs::create_dir_all(&folder)?;
    let temporary = folder.join(format!("{name}.tmp"));
    std::fs::write(&temporary, text)?;
    std::fs::rename(&temporary, folder.join(name))
}

enum Job {
    Save(&'static str, String),
    Flush(Sender<()>),
}

/// One thread, so saves land in the order they were made and never on the
/// typing path.
static WRITER: LazyLock<Mutex<Sender<Job>>> = LazyLock::new(|| {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for job in rx {
            match job {
                // A failed save leaves the old file; the next change tries
                // again.
                Job::Save(name, text) => drop(write(name, &text)),
                Job::Flush(done) => drop(done.send(())),
            }
        }
    });
    Mutex::new(tx)
});

pub fn save(name: &'static str, text: String) {
    let _ = super::shared::lock(&WRITER).send(Job::Save(name, text));
}

/// Waits for saves under way, before the app ends.
pub fn flush() {
    let (tx, rx) = channel();
    let _ = super::shared::lock(&WRITER).send(Job::Flush(tx));
    let _ = rx.recv_timeout(Duration::from_secs(2));
}
