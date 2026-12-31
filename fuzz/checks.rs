// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! What must hold for any file and any question. The fuzzer and `cargo test` both ask here.

use beonux_inventory::{Filters, Inventory, Language, Search};

/// A file is refused, or every part of it can be shown and found.
pub fn read(text: &str) {
    let Ok(inventory) = Inventory::read(text) else {
        return;
    };
    for language in [Language::English, Language::French] {
        let search = Search::new(&inventory, language);
        assert_eq!(search.parts().len(), inventory.parts.len());
        assert_eq!(search.find("", &Filters::default()).len(), inventory.parts.len());
        let choices = search.choices("", &Filters::default());
        assert_eq!(choices.kinds.values().sum::<usize>(), inventory.parts.len());
    }
}

/// A further word never adds an answer, and no answer comes twice.
pub fn ask(question: &str, search: &Search) {
    let ids = |question: &str| {
        let found = search.find(question, &Filters::default());
        let mut ids: Vec<_> = found.iter().map(|shown| shown.part.id.clone()).collect();
        ids.sort_unstable();
        ids
    };
    let all = ids(question);
    assert!(all.windows(2).all(|two| two[0] != two[1]), "an answer comes twice");
    let first: String = question.split_inclusive('\n').next().unwrap_or_default().to_owned();
    let more = ids(&first);
    assert!(
        all.iter().all(|id| more.binary_search(id).is_ok()),
        "a further word added an answer"
    );
}

/// The sample in English.
pub fn sample() -> Search {
    let inventory = Inventory::read(include_str!("../tests/inventory.json"));
    Search::new(&inventory.expect("the sample is whole"), Language::English)
}
