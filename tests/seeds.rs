// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the fuzzer once kept is tried again with every test.

use std::fs;
use std::path::Path;

#[path = "../fuzz/checks.rs"]
mod checks;

fn seeds(target: &str) -> Vec<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/corpus").join(target);
    let files = fs::read_dir(folder)
        .unwrap()
        .map(|file| fs::read(file.unwrap().path()).unwrap());
    files
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .collect()
}

#[test]
fn every_kept_file_is_refused_or_shown() {
    let seeds = seeds("read");
    assert!(seeds.len() > 5);
    for text in &seeds {
        checks::read(text);
    }
}

#[test]
fn every_kept_question_keeps_the_rules() {
    let (seeds, search) = (seeds("ask"), checks::sample());
    assert!(seeds.len() > 5);
    for question in &seeds {
        checks::ask(question, &search);
    }
}
