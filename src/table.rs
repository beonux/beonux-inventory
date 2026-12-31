// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `web/words.toml`: what people see, and the words that mean the same to them.
//!
//! The file is ours and part of the program, so this reads only what it uses of TOML: headings, texts
//! and lists of texts.

use std::collections::BTreeMap;

use crate::words::split;

const FILE: &str = include_str!("../web/words.toml");

/// A language of the search.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    /// English.
    #[default]
    English,
    /// French.
    French,
}

impl Language {
    /// `en` or `fr`, also inside of a longer name such as `fr_CA.UTF-8`. Any other language gets English.
    #[must_use]
    pub fn from_locale(locale: &str) -> Self {
        match locale.split(['_', '-', '.', '@']).next() {
            Some("fr") => Self::French,
            _ => Self::English,
        }
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::French => "fr",
        }
    }
}

/// Everything in the file.
pub struct Table {
    texts: BTreeMap<String, &'static str>,
    groups: Vec<&'static str>,
}

impl Table {
    /// Read the file.
    pub fn read() -> Self {
        let mut table = Self {
            texts: BTreeMap::new(),
            groups: Vec::new(),
        };
        let mut heading = "";
        for line in FILE.lines().map(str::trim) {
            if let Some(name) = line.strip_prefix('[').and_then(|line| line.strip_suffix(']')) {
                heading = name;
            } else if let Some((name, text)) = line.split_once(" = \"") {
                table
                    .texts
                    .insert(format!("{heading}.{name}"), text.trim_end_matches('"'));
            } else if let Some(group) = line.strip_prefix('"') {
                table.groups.push(group.trim_end_matches(['"', ',']));
            }
        }
        table
    }

    /// A text of the file, such as `kinds.app`. Nothing when the file has none of this name.
    pub fn text(&self, language: Language, name: &str) -> &'static str {
        self.texts
            .get(&format!("{}.{name}", language.key()))
            .copied()
            .unwrap_or_default()
    }

    /// Each word with the others that mean the same.
    pub fn same(&self) -> BTreeMap<String, Vec<String>> {
        let mut same: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for group in &self.groups {
            let words = split(group);
            for word in &words {
                let others = same.entry(word.clone()).or_default();
                others.extend(words.iter().filter(|other| *other != word).cloned());
            }
        }
        same
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_read_in_both_languages() {
        let table = Table::read();
        assert_eq!(table.text(Language::English, "kinds.app"), "Apps");
        assert_eq!(
            table.text(Language::French, "families.open"),
            "Peu de conditions : MIT, BSD, Apache"
        );
        assert_eq!(table.text(Language::French, "no such name"), "");
        let names = |key: &str| {
            let names = table.texts.keys().filter_map(|name| name.strip_prefix(key));
            names.map(str::to_owned).collect::<Vec<_>>()
        };
        assert_eq!(names("en."), names("fr."));
        assert_eq!(
            FILE.lines().filter(|line| line.starts_with("  \"")).count(),
            table.groups.len()
        );
    }

    #[test]
    fn words_of_one_line_find_each_other() {
        let same = Table::read().same();
        assert_eq!(same["photo"], ["picture", "image", "wallpaper", "fond", "heic", "jpeg"]);
        assert!(
            same["key"].contains(&"usb".to_owned()) && same["key"].contains(&"keyboard".to_owned()),
            "two lines"
        );
        assert!(!same.contains_key("constructor"));
    }

    #[test]
    fn a_locale_names_its_language() {
        for (locale, language) in [
            ("fr_CA.UTF-8", Language::French),
            ("fr", Language::French),
            ("C", Language::English),
        ] {
            assert_eq!(Language::from_locale(locale), language);
        }
        assert_eq!(Language::from_locale("frr_DE"), Language::default(), "another language");
    }
}
