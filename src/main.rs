// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Asks the inventory from a terminal or from another program, such as the launcher.

#![forbid(unsafe_code)]

use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use beonux_inventory::{Filters, Inventory, Language, Search, Shown, quoted};

/// Where the image has the list.
const FILE: &str = "/usr/share/beonux/inventory.json";
const HELP: &str = "\
Search everything that Beonux is made of.

Usage: beonux-inventory [OPTION]... [WORD]...

Without a word it answers each line of the standard input with one line, until the input ends.

  --file FILE        another list than /usr/share/beonux/inventory.json
  --language CODE    en or fr, instead of the language of the person
  --most NUMBER      the most answers to write, 20 if not given
  --version          write the version
  --help             write this help

An answer is one line of JSON: the question, how many parts were found, and the first of them.";

/// What the person asked for.
struct Call {
    file: String,
    language: Language,
    most: usize,
    words: Vec<String>,
}

impl Call {
    fn read(mut given: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut call = Self {
            file: FILE.to_owned(),
            language: language_of_person(),
            most: 20,
            words: Vec::new(),
        };
        while let Some(word) = given.next() {
            if word == "--" {
                call.words.extend(given.by_ref());
            } else if word.starts_with("--") {
                let value = given
                    .next()
                    .ok_or_else(|| format!("{word}: something is missing behind it"));
                call.choose(&word, value)?;
            } else {
                call.words.push(word);
            }
        }
        Ok(call)
    }

    /// Take the value of an option.
    fn choose(&mut self, option: &str, value: Result<String, String>) -> Result<(), String> {
        match option {
            "--file" => self.file = value?,
            "--language" => self.language = Language::from_locale(&value?),
            "--most" => self.most = value?.parse().map_err(|_| "--most needs a number".to_owned())?,
            _ => return Err(format!("{option}: there is no such option")),
        }
        Ok(())
    }
}

/// From the first of these that is set.
fn language_of_person() -> Language {
    let set = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| std::env::var(name).ok());
    set.into_iter()
        .find(|locale| !locale.is_empty())
        .map_or(Language::English, |locale| Language::from_locale(&locale))
}

/// The answer to one question, as one line of JSON.
fn answer(search: &Search, question: &str, most: usize) -> String {
    let found = search.find(question, &Filters::default());
    let parts: Vec<_> = found.iter().take(most).map(|shown| line(shown)).collect();
    format!(
        "{{\"question\":{},\"found\":{},\"parts\":[{}]}}",
        quoted(question),
        found.len(),
        parts.join(",")
    )
}

fn line(shown: &Shown) -> String {
    let part = &shown.part;
    let texts = [
        ("id", &part.id),
        ("name", &shown.name),
        ("kind", &part.kind),
        ("version", &part.version),
        ("what", &shown.what),
        ("licence", &part.licence),
        ("source", &part.source),
    ];
    let fields: Vec<_> = texts
        .iter()
        .map(|(name, text)| format!("\"{name}\":{}", quoted(text)))
        .collect();
    format!("{{{}}}", fields.join(","))
}

fn run(call: &Call) -> Result<(), String> {
    let text = std::fs::read_to_string(&call.file).map_err(|why| format!("{}: {why}", call.file))?;
    let inventory = Inventory::read(&text).map_err(|why| format!("{}: {why}", call.file))?;
    let search = Search::new(&inventory, call.language);
    let mut out = io::stdout().lock();
    if !call.words.is_empty() {
        return write(&mut out, &answer(&search, &call.words.join(" "), call.most));
    }
    for question in io::stdin().lock().lines() {
        write(
            &mut out,
            &answer(&search, &question.map_err(|why| why.to_string())?, call.most),
        )?;
    }
    Ok(())
}

/// Each answer goes out at once, as somebody waits for it.
fn write(out: &mut impl Write, answer: &str) -> Result<(), String> {
    writeln!(out, "{answer}")
        .and_then(|()| out.flush())
        .map_err(|why| why.to_string())
}

fn main() -> ExitCode {
    let given: Vec<String> = std::env::args().skip(1).collect();
    match given.first().map(String::as_str) {
        Some("--help" | "-h") => println!("{HELP}"),
        Some("--version" | "-V") => println!("beonux-inventory {}", env!("CARGO_PKG_VERSION")),
        _ => {
            if let Err(why) = Call::read(given.into_iter()).and_then(|call| run(&call)) {
                eprintln!("beonux-inventory: {why}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}
