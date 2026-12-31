// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Asks the inventory from a terminal or from another program, such as the launcher.

#![forbid(unsafe_code)]

use std::ffi::OsString;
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
enum Wish {
    Help,
    Version,
    Answers(Call),
}

/// How to look, and for what.
struct Call {
    file: String,
    language: Language,
    most: usize,
    words: Vec<String>,
}

impl Wish {
    fn read(given: Vec<String>) -> Result<Self, String> {
        let mut given = given.into_iter();
        let mut call = Call {
            file: FILE.to_owned(),
            language: language_of_person(),
            most: 20,
            words: Vec::new(),
        };
        while let Some(word) = given.next() {
            match word.as_str() {
                "--help" | "-h" => return Ok(Self::Help),
                "--version" | "-V" => return Ok(Self::Version),
                "--" => call.words.extend(given.by_ref()),
                option if option.starts_with("--") => {
                    let missing = || Err(format!("{option}: something is missing behind it"));
                    call.choose(option, given.next().map_or_else(missing, Ok))?;
                }
                _ => call.words.push(word),
            }
        }
        Ok(Self::Answers(call))
    }
}

/// A word of the call, which may be any bytes.
fn text(word: OsString) -> Result<String, String> {
    word.into_string()
        .map_err(|word| format!("{}: this is not UTF-8 text", word.to_string_lossy()))
}

impl Call {
    /// Take the value of an option.
    fn choose(&mut self, option: &str, value: Result<String, String>) -> Result<(), String> {
        match option {
            "--file" => self.file = value?,
            "--language" => self.language = value.and_then(|code| language(&code))?,
            "--most" => self.most = value.and_then(|digits| number(&digits))?,
            _ => return Err(format!("{option}: there is no such option")),
        }
        Ok(())
    }
}

fn number(digits: &str) -> Result<usize, String> {
    digits.parse().map_err(|_| "--most needs a number".to_owned())
}

/// Only a language that the list has. A person who names another one hears so, instead of getting English.
fn language(code: &str) -> Result<Language, String> {
    match code.split(['_', '-', '.']).next() {
        Some("en" | "fr") => Ok(Language::from_locale(code)),
        _ => Err(format!("--language takes en or fr, not {code}")),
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
    for line in io::stdin().lock().split(b'\n') {
        let line = line.map_err(|why| why.to_string())?;
        // Who asks waits for one line. So a line with damaged letters gets its answer too.
        let question = String::from_utf8_lossy(&line);
        write(&mut out, &answer(&search, question.trim_end_matches('\r'), call.most))?;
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
    let words: Result<Vec<_>, _> = std::env::args_os().skip(1).map(text).collect();
    let done = match words.and_then(Wish::read) {
        Ok(Wish::Help) => write(&mut io::stdout(), HELP),
        Ok(Wish::Version) => write(
            &mut io::stdout(),
            concat!("beonux-inventory ", env!("CARGO_PKG_VERSION")),
        ),
        Ok(Wish::Answers(call)) => run(&call),
        Err(why) => Err(why),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("beonux-inventory: {why}");
            ExitCode::FAILURE
        }
    }
}
