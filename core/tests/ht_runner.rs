use happy_telex_core::run_line;
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn abc_echoes_abc() {
    assert_eq!(run_line("abc"), "abc");
}

#[test]
fn sentence_with_boundaries_echoes() {
    assert_eq!(run_line("hello, world!"), "hello, world!");
}

#[test]
fn ht_binary_echoes_lines() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ht"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"abc\nxin chao\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "abc\nxin chao\n");
}
