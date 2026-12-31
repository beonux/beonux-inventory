// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The questions that both programs must answer alike, and what holds for any question.

use std::collections::BTreeSet;

use crate::json::{self, Value};
use crate::{Filters, Inventory, Language, Search};

const PARTS: &str = include_str!("../tests/inventory.json");

fn search(language: Language) -> Search {
    Search::new(&Inventory::read(PARTS).unwrap(), language)
}

fn ids(search: &Search, question: &str, filters: &Filters) -> Vec<String> {
    search
        .find(question, filters)
        .into_iter()
        .map(|shown| shown.part.id.clone())
        .collect()
}

#[test]
fn every_question_gets_the_answers_that_the_website_gives() {
    let file = json::read(include_str!("../tests/questions.json")).unwrap();
    let both = [search(Language::English), search(Language::French)];
    let questions = file.field("questions").and_then(Value::list).unwrap();
    assert!(questions.len() > 30);
    for one in questions {
        let text = |name| one.field(name).and_then(Value::text).unwrap();
        let wanted: Vec<_> = one
            .field("answers")
            .and_then(Value::list)
            .unwrap()
            .iter()
            .filter_map(Value::text)
            .collect();
        let search = &both[usize::from(Language::from_locale(text("language")) == Language::French)];
        assert_eq!(
            ids(search, text("question"), &Filters::default()),
            wanted,
            "{}: {}",
            text("question"),
            text("why")
        );
    }
}

#[test]
fn a_further_word_never_adds_an_answer() {
    let search = search(Language::English);
    let words: BTreeSet<_> = search.parts().iter().flat_map(|shown| shown.what.split(' ')).collect();
    for (first, second) in words.iter().zip(words.iter().rev()) {
        let before: BTreeSet<_> = ids(&search, first, &Filters::default()).into_iter().collect();
        let after = ids(&search, &format!("{first} {second}"), &Filters::default());
        assert!(after.iter().all(|id| before.contains(id)), "{first} {second}");
    }
}

#[test]
fn every_part_is_found_by_its_own_name() {
    for search in [search(Language::English), search(Language::French)] {
        for shown in search.parts() {
            assert!(
                ids(&search, &shown.name, &Filters::default()).contains(&shown.part.id),
                "{}",
                shown.name
            );
        }
    }
}

#[test]
fn a_filter_leaves_what_its_choice_counts() {
    let search = search(Language::English);
    let only = |filters: Filters| ids(&search, "", &filters).len();
    let choices = search.choices("", &Filters::default());
    assert_eq!(choices.kinds.values().sum::<usize>(), search.parts().len());
    let mut tried = 0;
    let name = |name: &String| Some(name.clone());
    for (kind, count) in &choices.kinds {
        tried += usize::from(
            only(Filters {
                kind: name(kind),
                ..Filters::default()
            }) == *count,
        );
    }
    for (family, count) in &choices.families {
        tried += usize::from(
            only(Filters {
                family: name(family),
                ..Filters::default()
            }) == *count,
        );
    }
    for (place, count) in &choices.places {
        tried += usize::from(
            only(Filters {
                place: name(place),
                ..Filters::default()
            }) == *count,
        );
    }
    for (maker, count) in &choices.makers {
        tried += usize::from(
            only(Filters {
                maker: name(maker),
                ..Filters::default()
            }) == *count,
        );
    }
    let all = [&choices.kinds, &choices.families, &choices.places, &choices.makers];
    assert_eq!(tried, all.iter().map(|choice| choice.len()).sum::<usize>());
    assert_eq!(
        only(Filters {
            rust: true,
            ..Filters::default()
        }),
        choices.rust
    );
}

#[test]
fn a_choice_counts_with_the_other_filters_and_not_its_own() {
    let search = search(Language::English);
    let filters = Filters {
        kind: Some("app".to_owned()),
        rust: true,
        ..Filters::default()
    };
    let (free, narrow) = (
        search.choices("beonux", &Filters::default()),
        search.choices("beonux", &filters),
    );
    assert!(narrow.kinds.len() > 1, "the other kinds can still be chosen");
    assert!(narrow.makers.values().sum::<usize>() < free.makers.values().sum::<usize>());
    assert_eq!(
        narrow.rust,
        search
            .find("beonux", &Filters { rust: false, ..filters })
            .iter()
            .filter(|shown| shown.part.language == "Rust")
            .count()
    );
}

#[test]
fn a_part_says_what_it_is_in_the_language_of_the_person() {
    let search = search(Language::French);
    let one = |id: &str| search.parts().iter().find(|shown| shown.part.id == id).unwrap();
    assert_eq!(one("package/beonux-preview").name, "Aperçu");
    assert_eq!(
        (one("package/bash").kind.as_str(), one("package/bash").foreign),
        ("Outils", false)
    );
    let library = search
        .parts()
        .iter()
        .find(|shown| shown.part.what.en.is_empty())
        .unwrap();
    assert!(
        library.what.starts_with("Une bibliothèque utilisée dans "),
        "{}",
        library.what
    );
    let english = PARTS.replace(r#""fr": "La ligne de commande habituelle de Linux.""#, r#""fr": """#);
    assert_ne!(english, PARTS);
    let half = Search::new(&Inventory::read(&english).unwrap(), Language::French);
    let bash = half
        .parts()
        .iter()
        .find(|shown| shown.part.id == "package/bash")
        .unwrap();
    assert_eq!(
        (bash.what.as_str(), bash.foreign),
        ("The usual command line of Linux.", true)
    );
}
