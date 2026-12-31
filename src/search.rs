// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The search. `docs/RULES.md` says what it does, and the website does the same.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;

use crate::inventory::{Inventory, Part};
use crate::table::{Language, Table};
use crate::words::{nearest, split};

/// A place needs so many projects to be a choice of its own.
const MANY: usize = 10;
/// What a match counts, in tenths of the weight. Whole numbers, so that equal answers are equal.
const ITSELF: u32 = 10;
const BEGINS: u32 = 7;
const MEANS_THE_SAME: u32 = 5;
const MISTYPED: u32 = 4;
/// What a part gets that we chose, in the same tenths.
const CHOSEN: u32 = 10;

/// The families of licences, by how their names begin. What none of them knows has terms of its own.
/// This helps to find a part, and is no legal advice: the text of the licence decides.
const FAMILIES: [(&str, &str); 4] = [
    (
        "open",
        "MIT Apache BSD 0BSD ISC Zlib zlib CC0 CC-PDM CC-BY-4 Unlicense X11 HPND SMLNJ Unicode PSF Python curl libpng libtiff IJG \
         BSL Beerware FSFUL FSFAP NCSA PostgreSQL OLDAP OpenSSL Info-ZIP bzip2 WTFPL Artistic PublicDomain Public-Domain",
    ),
    ("part", "LGPL MPL EPL CDDL SISSL"),
    ("all", "GPL AGPL GFDL EUPL Sleepycat CC-BY-SA"),
    ("font", "OFL"),
];

/// What narrows the answers. Empty fields narrow nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Filters {
    /// The kind, such as `app`.
    pub kind: Option<String>,
    /// The family of licences: `open`, `part`, `all`, `font` or `own`.
    pub family: Option<String>,
    /// Where the original project is, such as `github.com`, or `other`.
    pub place: Option<String>,
    /// Who built it: `beonux`, `arch` or `cachyos`.
    pub maker: Option<String>,
    /// Only parts that are written in Rust.
    pub rust: bool,
}

/// How many parts each choice would leave, with all other filters on. A choice that would leave none is missing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Choices {
    /// By kind.
    pub kinds: BTreeMap<String, usize>,
    /// By family of licences. A part can be in several.
    pub families: BTreeMap<String, usize>,
    /// By the place of the original project.
    pub places: BTreeMap<String, usize>,
    /// By who built it.
    pub makers: BTreeMap<String, usize>,
    /// Written in Rust.
    pub rust: usize,
}

/// A part as the search shows it, in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    /// The part itself, as the file has it.
    pub part: Part,
    /// Its name in this language.
    pub name: String,
    /// What it does. For a library inside our programs it names them.
    pub what: String,
    /// Whether `what` is English although another language was asked for.
    pub foreign: bool,
    /// Its kind in this language, such as `Apps`.
    pub kind: String,
    /// The families of its licences.
    pub families: Vec<&'static str>,
    /// Where the original project is, or `other`.
    pub place: String,
    /// Who built it: `beonux`, `arch` or `cachyos`.
    pub maker: &'static str,
}

/// The parts that have a word, and how much it says about each.
type Places = Vec<(usize, u32)>;

/// All parts in one language, ready to be asked.
pub struct Search {
    parts: Vec<Shown>,
    /// Each word with the parts that have it, and how much it says about each.
    index: BTreeMap<String, Places>,
    same: BTreeMap<String, Vec<String>>,
}

impl Search {
    /// Learn every word of the parts.
    #[must_use]
    pub fn new(inventory: &Inventory, language: Language) -> Self {
        let table = Table::read();
        let parts = shown(inventory, language, &table);
        let mut index: BTreeMap<String, Places> = BTreeMap::new();
        for (at, part) in parts.iter().enumerate() {
            for (word, weight) in weights(part, language) {
                index.entry(word).or_default().push((at, weight));
            }
        }
        Self {
            parts,
            index,
            same: table.same(),
        }
    }

    /// Every part, in the order that a question without words gives.
    #[must_use]
    pub fn parts(&self) -> &[Shown] {
        &self.parts
    }

    /// The parts that have something for each word of the question, the best first.
    #[must_use]
    pub fn find(&self, question: &str, filters: &Filters) -> Vec<&Shown> {
        let found = self.found(question).into_iter().map(|at| &self.parts[at]);
        found.filter(|part| Kept::new(part, filters).by_all()).collect()
    }

    /// What each filter would leave of the answers to this question.
    #[must_use]
    pub fn choices(&self, question: &str, filters: &Filters) -> Choices {
        let mut choices = Choices::default();
        for at in self.found(question) {
            let part = &self.parts[at];
            let kept = Kept::new(part, filters);
            let count =
                |choice: &mut BTreeMap<String, usize>, name: &str| *choice.entry(name.to_owned()).or_default() += 1;
            if kept.but_for(0) {
                count(&mut choices.kinds, &part.part.kind);
            }
            if kept.but_for(1) {
                part.families
                    .iter()
                    .for_each(|family| count(&mut choices.families, family));
            }
            if kept.but_for(2) {
                count(&mut choices.places, &part.place);
            }
            if kept.but_for(3) {
                count(&mut choices.makers, part.maker);
            }
            choices.rust += usize::from(kept.but_for(4) && part.part.language == "Rust");
        }
        choices
    }

    /// The places of the answers in the list, the best first.
    fn found(&self, question: &str) -> Vec<usize> {
        let words = split(question);
        if words.is_empty() {
            return (0..self.parts.len()).collect();
        }
        let sums = self.sums(&words).into_iter().enumerate();
        let mut found: Vec<_> = sums.filter_map(|(at, sum)| sum.map(|sum| (Reverse(sum), at))).collect();
        found.sort_unstable();
        found.into_iter().map(|(_, at)| at).collect()
    }

    /// What all words together say about each part. Nothing for a part that one of them does not fit.
    fn sums(&self, words: &[String]) -> Vec<Option<u32>> {
        let mut sums: Vec<_> = self
            .parts
            .iter()
            .map(|part| Some(u32::from(part.part.direct) * CHOSEN))
            .collect();
        // A word that is asked twice counts twice, but is looked up once.
        let mut known: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
        for word in words {
            let scores = known.entry(word).or_insert_with(|| self.scores(word));
            for (sum, score) in sums.iter_mut().zip(scores) {
                *sum = sum.filter(|_| *score > 0).map(|sum| sum.saturating_add(*score));
            }
        }
        sums
    }

    /// What one word of a question says about each part. Zero is nothing.
    fn scores(&self, word: &str) -> Vec<u32> {
        let mut scores = vec![0; self.parts.len()];
        for (places, share) in self.matches(word) {
            for (at, weight) in places {
                scores[*at] = scores[*at].max(weight * share);
            }
        }
        scores
    }

    /// The known words that fit this one, each with its places and its share.
    fn matches(&self, word: &str) -> Vec<(&Places, u32)> {
        let beginning = self.index.range::<str, _>((Bound::Included(word), Bound::Unbounded));
        let beginning = beginning.take_while(|(known, _)| known.starts_with(word));
        let share = |known: &str| if known == word { ITSELF } else { BEGINS };
        let mut matches: Vec<_> = beginning.map(|(known, places)| (places, share(known))).collect();
        let same = self.same.get(word).into_iter().flatten();
        matches.extend(
            same.filter_map(|other| self.index.get(other))
                .map(|places| (places, MEANS_THE_SAME)),
        );
        if matches.is_empty() {
            matches.extend(self.mistyped(word).map(|places| (places, MISTYPED)));
        }
        matches
    }

    /// The places of the known word that is most like this one. Short words are like too many.
    fn mistyped(&self, word: &str) -> Option<&Places> {
        let known = self.index.keys().map(String::as_str);
        let near = (word.len() > 3).then(|| nearest(word, known)).flatten();
        near.and_then(|near| self.index.get(near))
    }
}

/// Which filters a part passes: kind, family, place, maker and Rust.
struct Kept([bool; 5]);

impl Kept {
    fn new(part: &Shown, filters: &Filters) -> Self {
        let fits = |wanted: &Option<String>, has: &str| wanted.as_deref().is_none_or(|wanted| wanted == has);
        Self([
            fits(&filters.kind, &part.part.kind),
            filters
                .family
                .as_deref()
                .is_none_or(|family| part.families.contains(&family)),
            fits(&filters.place, &part.place),
            fits(&filters.maker, part.maker),
            !filters.rust || part.part.language == "Rust",
        ])
    }

    fn by_all(&self) -> bool {
        self.0.iter().all(|kept| *kept)
    }

    /// Whether every filter but this one keeps the part.
    fn but_for(&self, one: usize) -> bool {
        self.0.iter().enumerate().all(|(at, kept)| *kept || at == one)
    }
}

/// Every part as people see it who read this language.
fn shown(inventory: &Inventory, language: Language, table: &Table) -> Vec<Shown> {
    let names = inventory.our_names(language);
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    for part in &inventory.parts {
        *places.entry(host(&part.source)).or_default() += 1;
    }
    let one = |part: &Part| {
        let place = host(&part.source);
        let many = !place.is_empty() && places[place] >= MANY;
        let (what, foreign) = sentence(part, language, &names, table);
        Shown {
            name: part.called(language).to_owned(),
            what,
            foreign,
            kind: table.text(language, &format!("kinds.{}", part.kind)).to_owned(),
            families: families(&part.licence),
            place: if many { place } else { "other" }.to_owned(),
            maker: maker(&part.maker).map_or("beonux", |(key, _)| key),
            part: Part {
                inside: in_our_words(&part.inside, &names),
                ..part.clone()
            },
        }
    };
    inventory.parts.iter().map(one).collect()
}

fn in_our_words(inside: &[String], names: &BTreeMap<&str, &str>) -> Vec<String> {
    let name = |name: &String| {
        names
            .get(name.as_str())
            .map_or_else(|| name.clone(), |ours| (*ours).to_owned())
    };
    inside.iter().map(name).collect()
}

/// What a part does, and whether that is said in English to somebody who reads another language.
fn sentence(part: &Part, language: Language, names: &BTreeMap<&str, &str>, table: &Table) -> (String, bool) {
    match (part.what.in_language(language), part.what.en.as_str()) {
        (_, "") => (
            table
                .text(language, "part_of")
                .replace("{names}", &in_our_words(&part.inside, names).join(", ")),
            false,
        ),
        ("", english) => (english.to_owned(), true),
        (said, _) => (said.to_owned(), false),
    }
}

/// The three who build packages, with the names that people know.
fn maker(name: &str) -> Option<(&'static str, &'static str)> {
    let known = [("beonux", "Beonux"), ("arch", "Arch Linux"), ("cachyos", "CachyOS")];
    known.into_iter().find(|(key, _)| *key == name)
}

/// The place of an address, as people say it.
fn host(address: &str) -> &str {
    let place = address.split_once("//").map_or("", |(_, rest)| rest);
    let place = place.split(['/', '?', '#']).next().unwrap_or_default();
    place.strip_prefix("www.").unwrap_or(place)
}

/// The words of a part, each with the most that it says about it.
fn weights(shown: &Shown, language: Language) -> BTreeMap<String, u32> {
    let part = &shown.part;
    let maker = maker(&part.maker);
    let author = if maker.is_some() { "" } else { &part.maker };
    let address = part
        .source
        .strip_prefix("https://")
        .or(part.source.strip_prefix("http://"))
        .unwrap_or(&part.source);
    let said = [
        (shown.name.clone(), 10),
        (format!("{} {}", part.name, part.words.in_language(language)), 6),
        (shown.what.clone(), 4),
        (
            format!(
                "{} {} {} {}",
                shown.kind,
                part.licence,
                part.language,
                maker.map_or("Beonux", |(_, name)| name)
            ),
            3,
        ),
        (format!("{address} {author} {}", part.why.in_language(language)), 2),
        (format!("{} {}", part.needed_by.join(" "), part.inside.join(" ")), 1),
    ];
    let mut weights = BTreeMap::new();
    for (text, weight) in said {
        for word in split(&text) {
            // The heaviest place comes first.
            weights.entry(word).or_insert(weight);
        }
    }
    weights
}

/// The families that an expression names, in the order of the alphabet.
fn families(licence: &str) -> Vec<&'static str> {
    let mut names = Vec::new();
    let mut words = licence.split_whitespace();
    while let Some(word) = words.next() {
        if word == "WITH" {
            // What follows is an exception to a licence, not a licence.
            words.next();
            continue;
        }
        let inside = word.split(|sign: char| !(sign.is_ascii_alphanumeric() || ".:+/-".contains(sign)));
        names.extend(
            inside
                .map(|name| name.trim_start_matches(['.', ':', '+', '/', '-']))
                .filter(|name| !name.is_empty()),
        );
    }
    let names = names.into_iter().filter(|name| !["OR", "AND"].contains(name));
    names.map(family).collect::<BTreeSet<_>>().into_iter().collect()
}

fn family(name: &str) -> &'static str {
    let plain = name
        .strip_prefix("LicenseRef-")
        .or(name.strip_prefix("custom:"))
        .unwrap_or(name);
    let known = FAMILIES
        .iter()
        .find(|(_, starts)| starts.split_whitespace().any(|start| plain.starts_with(start)));
    known.map_or("own", |(family, _)| family)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_licence_names_its_families() {
        assert_eq!(families("MIT OR Apache-2.0"), ["open"]);
        assert_eq!(
            families("GPL-2.0-only WITH Linux-syscall-note AND (LGPL-2.1-or-later)"),
            ["all", "part"]
        );
        assert_eq!(families("custom:OFL LicenseRef-amd-ucode"), ["font", "own"]);
        assert_eq!(families("(-)"), [""; 0]);
    }

    #[test]
    fn an_address_has_a_place() {
        assert_eq!(host("https://www.gnu.org/software"), "gnu.org");
        assert_eq!(
            (host("http://a.example?b"), host(""), host("a.example")),
            ("a.example", "", "")
        );
    }
}
