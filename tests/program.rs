// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program, as another program calls it.

use std::io::Write;
use std::process::{Command, Output, Stdio};

const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/inventory.json");

/// Call it with these words, with this as its input.
fn call(words: &[&str], input: &[u8], locale: &str) -> Output {
    let mut program = Command::new(env!("CARGO_BIN_EXE_beonux-inventory"));
    let piped = program
        .args(words)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    piped.env_remove("LC_MESSAGES").env("LANG", "C").env("LC_ALL", locale);
    let mut child = piped.spawn().unwrap();
    // It may have ended before it reads anything.
    let _ = child.stdin.take().unwrap().write_all(input);
    child.wait_with_output().unwrap()
}

fn said(output: &Output) -> (bool, String, String) {
    let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
    (output.status.success(), text(&output.stdout), text(&output.stderr))
}

#[test]
fn words_get_one_line_of_json() {
    let (well, out, _) = said(&call(&["--file", SAMPLE, "--most", "1", "wi-fi", "network"], b"", ""));
    assert!(well);
    assert!(out.starts_with(r#"{"question":"wi-fi network","found":"#), "{out}");
    assert!(
        out.contains(r#""parts":[{"id":"package/iwd","name":"iwd","kind":"system","version":""#),
        "{out}"
    );
    assert_eq!((out.lines().count(), out.matches("\"id\"").count()), (1, 1));
}

#[test]
fn each_line_of_the_input_gets_a_line() {
    let (well, out, _) = said(&call(
        &["--file", SAMPLE, "--language", "fr"],
        "aper\u{e7}u\nzzzzzz\n".as_bytes(),
        "C",
    ));
    let lines: Vec<_> = out.lines().collect();
    assert!(well && lines.len() == 2 && lines[0].contains("Aperçu"), "{out}");
    assert_eq!(lines[1], r#"{"question":"zzzzzz","found":0,"parts":[]}"#);
}

#[test]
fn the_language_of_the_person_is_taken() {
    let what = |locale| said(&call(&["--file", SAMPLE, "--", "bash"], b"", locale)).1;
    assert!(what("fr_FR.UTF-8").contains("La ligne de commande"));
    assert!(what("de_DE.UTF-8").contains("The usual command line"));
}

#[test]
fn a_wrong_call_says_why() {
    let wrong: [(&[&str], &str); 7] = [
        (&["--file"], "--file: something is missing"),
        (&["--most", "many"], "--most needs a number"),
        (&["--most"], "--most: something is missing"),
        (&["--language"], "--language: something is missing"),
        (&["--language", "de"], "--language takes en or fr, not de"),
        (&["--colour"], "no such option"),
        (&["--file", "/no/such/file", "x"], "/no/such/file: "),
    ];
    for (words, why) in wrong {
        let (well, out, err) = said(&call(words, b"", ""));
        assert!(!well && out.is_empty() && err.contains(why), "{words:?}: {err}");
    }
    let (well, _, err) = said(&call(
        &["--file", concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"), "x"],
        b"",
        "",
    ));
    assert!(!well && err.contains("damaged at byte 0"), "{err}");
}

#[test]
fn a_damaged_line_does_not_end_the_session() {
    let (well, out, err) = said(&call(&["--file", SAMPLE], b"\xff\r\nbash\n", ""));
    let lines: Vec<_> = out.lines().collect();
    assert!(well && err.is_empty() && lines.len() == 2, "{out}{err}");
    assert!(lines[0].starts_with("{\"question\":\"\u{fffd}\","), "{out}");
    assert!(lines[1].contains(r#""id":"package/bash""#), "{out}");
}

#[test]
fn a_word_that_is_not_text_is_refused() {
    use std::os::unix::ffi::OsStrExt;
    let mut program = Command::new(env!("CARGO_BIN_EXE_beonux-inventory"));
    let output = program.arg(std::ffi::OsStr::from_bytes(b"caf\xe9")).output().unwrap();
    let (_, out, err) = said(&output);
    assert_eq!((output.status.code(), out.as_str()), (Some(1), ""));
    assert!(err.contains("is not UTF-8 text"), "{err}");
}

/// A folder can be opened, but nobody can read lines from it.
#[test]
fn an_input_that_cannot_be_read_is_said() {
    let mut program = Command::new(env!("CARGO_BIN_EXE_beonux-inventory"));
    let folder = std::fs::File::open(env!("CARGO_MANIFEST_DIR")).unwrap();
    let output = program.args(["--file", SAMPLE]).stdin(folder).output().unwrap();
    assert!(!output.status.success() && !output.stderr.is_empty());
}

#[test]
fn help_and_version_need_no_list() {
    assert!(said(&call(&["--help"], b"", "")).1.contains("--language CODE"));
    assert!(
        said(&call(&["wifi", "--help"], b"", ""))
            .1
            .starts_with("Search everything")
    );
    assert!(
        !said(&call(&["--file", SAMPLE, "--", "--help"], b"", ""))
            .1
            .contains("--language CODE")
    );
    assert_eq!(
        said(&call(&["--version"], b"", "")).1,
        concat!("beonux-inventory ", env!("CARGO_PKG_VERSION"), "\n")
    );
}

/// Only Linux has `/dev/full`, which refuses every byte.
#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_is_said() {
    for words in [&["--file", SAMPLE][..], &["--file", SAMPLE, "bash"]] {
        let full = std::fs::File::create("/dev/full").unwrap();
        let mut program = Command::new(env!("CARGO_BIN_EXE_beonux-inventory"));
        let mut child = program
            .args(words)
            .stdin(Stdio::piped())
            .stdout(full)
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(b"bash\n");
        let output = child.wait_with_output().unwrap();
        assert!(!output.status.success() && !output.stderr.is_empty(), "{words:?}");
    }
}
