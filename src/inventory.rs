// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `inventory.json`, checked and read. `docs/FORMAT.md` says what is in it.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fmt;

use crate::json::{self, Value};
use crate::table::Language;

/// The form of the file that this program reads.
const FORMAT: f64 = 1.0;
const KINDS: [&str; 9] = [
    "app", "desktop", "system", "driver", "firmware", "font", "picture", "library", "tool",
];

/// A text in both languages. One of them may be missing, and is empty then.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Said {
    /// In English.
    pub en: String,
    /// In French.
    pub fr: String,
}

impl Said {
    /// The text in this language.
    #[must_use]
    pub fn in_language(&self, language: Language) -> &str {
        match language {
            Language::English => &self.en,
            Language::French => &self.fr,
        }
    }
}

/// One part of Beonux, as the file has it. The fields are those of `docs/FORMAT.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// Kind and name, such as `package/iwd`.
    pub id: String,
    /// The name.
    pub name: String,
    /// Another name in a language, such as Aperçu for Preview.
    pub names: Said,
    /// The version, as its package says.
    pub version: String,
    /// What sort of thing it is, such as `app` or `library`.
    pub kind: String,
    /// What it does.
    pub what: Said,
    /// Why it is there.
    pub why: Said,
    /// What people type who do not know the name.
    pub words: Said,
    /// The licence, as an SPDX expression or in the words of the project.
    pub licence: String,
    /// The address of the original project.
    pub source: String,
    /// The address of our copy of the source. Empty before a release.
    pub our_source: String,
    /// The address of the package.
    pub package: String,
    /// Who built the package, or who wrote a library.
    pub maker: String,
    /// Whether we chose it. Otherwise another part needs it.
    pub direct: bool,
    /// Whether we wrote it.
    pub ours: bool,
    /// The parts that need it.
    pub needed_by: Vec<String>,
    /// Our programs that contain it.
    pub inside: Vec<String>,
    /// The files with the texts of its licences, below `/usr/share/licenses`. None leads out of that folder.
    pub texts: Vec<String>,
    /// The language that it is written in, if the build knows it.
    pub language: String,
}

/// The whole file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inventory {
    /// The version of Beonux.
    pub version: String,
    /// The day it was built.
    pub date: String,
    /// The parts, in the order of the search: ours, those that we chose, and those that others need.
    pub parts: Vec<Part>,
}

/// Why a file was not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// It is no JSON. The number is the first byte that does not fit.
    Broken(usize),
    /// It has another form, from a newer or an older Beonux.
    Format,
    /// This part, or the head of the file, lacks something or holds something that cannot be.
    Part(String, &'static str),
}

impl fmt::Display for Fault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Broken(at) => write!(out, "the list is damaged at byte {at}"),
            Self::Format => write!(out, "the list has another form than format 1, which this program reads"),
            Self::Part(id, field) => write!(out, "{id}: look at \"{field}\""),
        }
    }
}

impl std::error::Error for Fault {}

impl Inventory {
    /// Read the file. A list with holes helps nobody, so one part that lacks something stops the work.
    ///
    /// # Errors
    ///
    /// A [`Fault`] says what is wrong.
    pub fn read(text: &str) -> Result<Self, Fault> {
        let file = json::read(text).map_err(Fault::Broken)?;
        if file.field("format") != Some(&Value::Number(FORMAT)) {
            return Err(Fault::Format);
        }
        let head = Fields::new(&file, "the list");
        let (version, date) = (head.text("version"), head.text("date"));
        let parts = head.list("parts");
        head.whole()?;
        let mut parts = parts.iter().map(part).collect::<Result<Vec<_>, _>>()?;
        parts.sort_by_cached_key(|part| (!part.ours, !part.direct, part.name.to_lowercase(), part.id.clone()));
        match twice(&parts) {
            Some(id) => Err(Fault::Part(id.to_owned(), "id")),
            None => Ok(Self { version, date, parts }),
        }
    }

    /// The names that people see for our own programs, by the last word of their `id`.
    pub(crate) fn our_names(&self, language: Language) -> BTreeMap<&str, &str> {
        let ours = self.parts.iter().filter(|part| part.ours);
        ours.map(|part| {
            (
                part.id.split_once('/').map_or("", |(_, name)| name),
                part.called(language),
            )
        })
        .collect()
    }
}

impl Part {
    /// The name that people see who read this language.
    #[must_use]
    pub fn called(&self, language: Language) -> &str {
        match self.names.in_language(language) {
            "" => &self.name,
            name => name,
        }
    }
}

/// The `id` that two parts have.
fn twice(parts: &[Part]) -> Option<&str> {
    let mut ids: Vec<_> = parts.iter().map(|part| part.id.as_str()).collect();
    ids.sort_unstable();
    ids.windows(2).find(|two| two[0] == two[1]).map(|two| two[0])
}

/// The values of one part. What is wrong gives an empty value, and the first such field is kept until the end.
struct Fields<'a> {
    value: &'a Value,
    id: &'a str,
    wrong: Cell<Option<&'static str>>,
}

impl<'a> Fields<'a> {
    fn new(value: &'a Value, id: &'a str) -> Self {
        Self {
            value,
            id,
            wrong: Cell::new(None),
        }
    }

    /// Nothing was wrong, or the fault of the first field that was.
    fn whole(&self) -> Result<(), Fault> {
        self.wrong
            .get()
            .map_or(Ok(()), |field| Err(Fault::Part(self.id.to_owned(), field)))
    }

    /// The value, or an empty one with a note that this field is wrong.
    fn or_wrong<T: Default>(&self, field: &'static str, value: Option<T>) -> T {
        if value.is_none() {
            self.wrong.set(self.wrong.get().or(Some(field)));
        }
        value.unwrap_or_default()
    }

    /// The field, if it says anything at all.
    fn given(&self, field: &str) -> Option<&'a Value> {
        self.value.field(field).filter(|value| **value != Value::Null)
    }

    fn list(&self, field: &'static str) -> &'a [Value] {
        self.or_wrong(field, self.value.field(field).and_then(Value::list))
    }

    fn yes(&self, field: &'static str) -> bool {
        self.or_wrong(field, self.value.field(field).and_then(Value::yes))
    }

    /// A text that must be there. It may be empty.
    fn text(&self, field: &'static str) -> String {
        self.or_wrong(field, self.value.field(field).and_then(Value::text))
            .to_owned()
    }

    /// A text that must say something.
    fn some_text(&self, field: &'static str) -> String {
        let text = self.value.field(field).and_then(Value::text);
        self.or_wrong(field, text.filter(|text| !text.is_empty())).to_owned()
    }

    /// A text that may be missing, and is empty then.
    fn perhaps(&self, field: &'static str) -> String {
        self.given(field).map(|_| self.text(field)).unwrap_or_default()
    }

    /// An address of the web, or nothing.
    fn address(&self, field: &'static str) -> String {
        let address = self.perhaps(field);
        let opens = ["https://", "http://"].iter().any(|start| address.starts_with(start));
        self.or_wrong(field, (opens || address.is_empty()).then_some(address))
    }

    /// Texts in a list.
    fn texts(&self, field: &'static str) -> Vec<String> {
        let texts = self.list(field).iter().map(|text| text.text().map(str::to_owned));
        self.or_wrong(field, texts.collect())
    }

    /// Texts in a list that may be missing.
    fn perhaps_texts(&self, field: &'static str) -> Vec<String> {
        self.given(field).map(|_| self.texts(field)).unwrap_or_default()
    }

    /// Files below a folder, in a list that may be missing. No name may lead out of the folder.
    fn files(&self, field: &'static str) -> Vec<String> {
        let files = self.perhaps_texts(field);
        let is_below = |file: &String| file.split('/').all(|step| !matches!(step, "" | "." | ".."));
        let are_below = files.iter().all(is_below);
        self.or_wrong(field, are_below.then_some(files))
    }

    /// A text in both languages.
    fn said(&self, field: &'static str) -> Said {
        self.given(field)
            .map(|value| self.or_wrong(field, said(value)))
            .unwrap_or_default()
    }
}

/// Everyday words may be a list instead of one line.
fn said(value: &Value) -> Option<Said> {
    let both = Fields::new(value, "");
    let one = |language| match value.field(language) {
        Some(Value::List(_)) => both.texts(language).join(" "),
        _ => both.perhaps(language),
    };
    let said = Said {
        en: one("en"),
        fr: one("fr"),
    };
    (matches!(value, Value::Fields(_)) && both.whole().is_ok()).then_some(said)
}

fn part(value: &Value) -> Result<Part, Fault> {
    let id = value.field("id").and_then(Value::text).filter(|id| !id.is_empty());
    let fields = Fields::new(value, id.unwrap_or("a part without a name"));
    // An address may be empty, but not missing.
    fields.text("source");
    let part = Part {
        id: fields.some_text("id"),
        name: fields.some_text("name"),
        names: fields.said("names"),
        version: fields.text("version"),
        kind: fields.text("kind"),
        what: fields.said("what"),
        why: fields.said("why"),
        words: fields.said("words"),
        licence: fields.some_text("licence"),
        source: fields.address("source"),
        our_source: fields.address("our_source"),
        package: fields.address("package"),
        maker: fields.text("maker"),
        direct: fields.yes("direct"),
        ours: fields.yes("ours"),
        needed_by: fields.texts("needed_by"),
        inside: fields.perhaps_texts("inside"),
        texts: fields.files("texts"),
        language: fields.perhaps("language"),
    };
    fields.or_wrong("kind", KINDS.iter().find(|kind| **kind == part.kind).copied());
    let says = !(part.what.en.is_empty() && part.inside.is_empty());
    fields.or_wrong("what", says.then_some(()));
    fields.whole().map(|()| part)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHOLE: &str = r#"{"id": "package/a", "name": "a", "version": "1", "kind": "tool", "what": {"en": "Does it."},
        "licence": "MIT", "source": "https://a.example", "maker": "arch", "direct": true, "ours": false, "needed_by": []}"#;

    fn file(parts: &str) -> String {
        format!(r#"{{"format": 1, "version": "0.0.1", "date": "2026-12-31", "count": 1, "parts": [{parts}]}}"#)
    }

    /// What reading says once this text of a whole part is another one.
    fn with(old: &str, new: &str) -> Result<Inventory, Fault> {
        assert!(WHOLE.contains(old), "{old}");
        Inventory::read(&file(&WHOLE.replace(old, new)))
    }

    #[test]
    fn a_whole_part_is_read() {
        let inventory = with(
            r#""ours": false"#,
            r#""ours": true, "words": {"en": ["one", "two"], "fr": "un"}, "names": null"#,
        )
        .unwrap();
        let part = &inventory.parts[0];
        assert_eq!((part.words.en.as_str(), part.words.fr.as_str()), ("one two", "un"));
        assert_eq!(
            (inventory.version.as_str(), inventory.date.as_str()),
            ("0.0.1", "2026-12-31")
        );
        assert_eq!(inventory.our_names(Language::French)["a"], "a");
        assert!(part.inside.is_empty() && part.our_source.is_empty() && part.language.is_empty());
    }

    #[test]
    fn the_licence_files_of_a_part_are_read() {
        let sample = Inventory::read(include_str!("../tests/inventory.json")).unwrap();
        let part = sample.parts.iter().find(|part| part.id == "package/amd-ucode").unwrap();
        assert_eq!(part.texts, ["amd-ucode/LICENSE.amd-ucode"]);
        assert_eq!(with("", "").unwrap().parts[0].texts, [""; 0]);
    }

    #[test]
    fn a_part_with_a_hole_stops_the_work() {
        let wrong = [
            (r#""id": "package/a""#, r#""id": """#, "id"),
            (r#""name": "a", "#, "", "name"),
            (r#""version": "1""#, r#""version": 1"#, "version"),
            ("tool", "tools", "kind"),
            (r#""what": {"en": "Does it."}"#, r#""what": {"fr": "Le fait."}"#, "what"),
            (r#""what": {"en": "Does it."}"#, r#""what": {"en": 1}"#, "what"),
            (r#""what": {"en": "Does it."}"#, r#""what": {"en": [1]}"#, "what"),
            ("MIT", "", "licence"),
            ("https:", "file:", "source"),
            (r#""source": "https://a.example", "#, "", "source"),
            (r#""maker": "arch""#, r#""maker": null"#, "maker"),
            (r#""direct": true"#, r#""direct": 1"#, "direct"),
            (r#""needed_by": []"#, r#""needed_by": [1]"#, "needed_by"),
            (r#""needed_by": []"#, r#""needed_by": [], "inside": "b""#, "inside"),
            (r#""needed_by": []"#, r#""needed_by": [], "package": "a""#, "package"),
            (
                r#""needed_by": []"#,
                r#""needed_by": [], "texts": ["bash/../../../etc/passwd"]"#,
                "texts",
            ),
            (
                r#""needed_by": []"#,
                r#""needed_by": [], "texts": ["/etc/passwd"]"#,
                "texts",
            ),
            (r#""needed_by": []"#, r#""needed_by": [], "texts": [""]"#, "texts"),
            (
                r#""needed_by": []"#,
                r#""needed_by": [], "texts": "bash/LICENSE""#,
                "texts",
            ),
            (r#""needed_by": []"#, r#""needed_by": [], "package": 1"#, "package"),
            (r#""needed_by": []"#, r#""needed_by": [], "names": 1"#, "names"),
            (r#""needed_by": []"#, r#""needed_by": [], "why": 1"#, "why"),
            (r#""needed_by": []"#, r#""needed_by": [], "words": 1"#, "words"),
            (
                r#""needed_by": []"#,
                r#""needed_by": [], "our_source": 1"#,
                "our_source",
            ),
            (r#""needed_by": []"#, r#""needed_by": [], "language": 1"#, "language"),
            (r#""kind": "tool", "#, "", "kind"),
            (r#", "ours": false"#, "", "ours"),
        ];
        for (old, new, field) in wrong {
            let fault = with(old, new).unwrap_err();
            assert!(matches!(&fault, Fault::Part(_, name) if *name == field), "{fault}");
        }
    }

    #[test]
    fn the_file_itself_must_fit() {
        let whole = file(WHOLE);
        assert_eq!(Inventory::read(&whole[1..]), Err(Fault::Broken(8)));
        let newer = Inventory::read(&whole.replace("\"format\": 1", "\"format\": 2")).unwrap_err();
        assert!(newer.to_string().contains("format 1"));
        assert!(Fault::Broken(8).to_string().ends_with("byte 8"));
        for field in ["version", "date"] {
            let head = whole.replacen(&format!("\"{field}\""), "\"other\"", 1);
            assert_eq!(Inventory::read(&head), Err(Fault::Part("the list".to_owned(), field)));
        }
        let without = Inventory::read(r#"{"format": 1, "version": "", "date": ""}"#).unwrap_err();
        assert_eq!(without.to_string(), "the list: look at \"parts\"");
        let twice = Inventory::read(&file(&format!("{WHOLE},{WHOLE}")));
        assert_eq!(twice, Err(Fault::Part("package/a".to_owned(), "id")));
    }
}
