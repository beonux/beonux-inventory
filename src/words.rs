// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! From a text to the words that the search compares.

use crate::letters::{MARKS, PLAIN};

/// Small letters without accents, with one `s` at the end of a longer word left out.
pub fn split(text: &str) -> Vec<String> {
    let plain = fold(text);
    let divides = |letter: char| !(letter.is_ascii_alphanumeric() || letter == '+');
    let mut words = Vec::new();
    // Whether the run before was `wi` with a blank or a hyphen, so that `fi` belongs to it.
    let mut begun = false;
    for run in plain.split_inclusive(divides) {
        let word = run.trim_end_matches(divides);
        if begun && word == "fi" {
            words.pop();
            words.push("wifi".to_owned());
        } else if !word.is_empty() {
            words.push(single(word).to_owned());
        }
        begun = matches!(run, "wi " | "wi-");
    }
    words
}

/// A text in small letters without accents. A sign that no word can have divides words.
fn fold(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    for sign in text.chars() {
        if sign.is_ascii() {
            plain.push(sign.to_ascii_lowercase());
        } else {
            // One sign may become two, such as the Turkish İ.
            sign.to_lowercase()
                .filter_map(without_accent)
                .for_each(|sign| plain.push(sign));
        }
    }
    plain
}

/// Nothing for a mark, which belongs to the letter before it.
fn without_accent(sign: char) -> Option<char> {
    if sign.is_ascii() {
        return Some(sign);
    }
    if let Ok(at) = PLAIN.binary_search_by_key(&sign, |(accented, _)| *accented) {
        return Some(char::from(PLAIN[at].1));
    }
    let run = MARKS.partition_point(|(_, last)| *last < sign);
    let is_mark = MARKS.get(run).is_some_and(|(first, _)| *first <= sign);
    (!is_mark).then_some('\n')
}

fn single(word: &str) -> &str {
    match word.strip_suffix('s') {
        Some(rest) if word.len() > 3 && !rest.ends_with('s') => rest,
        _ => word,
    }
}

/// The known word most like a mistyped one: more than six in ten of their pairs of letters are the same.
/// `known` is in the order of the alphabet, and on a tie the first one wins.
pub fn nearest<'a>(word: &str, known: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let mine = pairs(word);
    let mut best = None;
    // A fraction, so that nothing is rounded.
    let (mut shared, mut of) = (3, 5);
    for other in known.filter(|other| other.len().abs_diff(word.len()) <= 2) {
        let theirs = pairs(other);
        let same = 2 * mine.iter().filter(|pair| theirs.binary_search(pair).is_ok()).count();
        let all = mine.len() + theirs.len();
        if same * of > shared * all {
            (best, shared, of) = (Some(other), same, all);
        }
    }
    best
}

/// Each letter with the next one, and the last with a blank. Each pair once, in order.
fn pairs(word: &str) -> Vec<[u8; 2]> {
    let next = word.bytes().skip(1).chain(*b" ");
    let mut pairs: Vec<_> = word.bytes().zip(next).map(|(one, two)| [one, two]).collect();
    pairs.sort_unstable();
    pairs.dedup();
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accents_capitals_and_other_signs_make_no_difference() {
        assert_eq!(split("Écran, É\u{0301}CRAN ecran’s"), ["ecran", "ecran", "ecran", "s"]);
        assert_eq!(split("İ \u{212a} ß 音 a\u{0940}b"), ["i", "k", "ab"]);
        assert_eq!(
            split("wi-fi Wi Fi wi  fi wi wi fi kiwi fish wi fish c++"),
            [
                "wifi", "wifi", "wi", "fi", "wi", "wifi", "kiwi", "fish", "wi", "fish", "c++"
            ]
        );
        assert_eq!(split("’ - …"), [""; 0]);
    }

    #[test]
    fn only_one_s_of_a_longer_word_goes() {
        assert_eq!(
            split("photos gas glass s ss class's"),
            ["photo", "gas", "glass", "s", "ss", "class", "s"]
        );
    }

    #[test]
    fn the_word_most_alike_is_the_nearest() {
        let known = ["passphrase", "password", "word"];
        assert_eq!(nearest("passwrod", known.into_iter()), Some("password"));
        assert_eq!(nearest("zzzz", known.into_iter()), None);
        // Three of five pairs are not more than six in ten.
        assert_eq!(nearest("abcde", ["abcxy"].into_iter()), None);
        assert_eq!(nearest("abcd", ["abcx", "abcy"].into_iter()), None);
        assert_eq!(
            nearest("abcdef", ["abcdex", "abcdey"].into_iter()),
            Some("abcdex"),
            "the first of two"
        );
        assert_eq!(nearest("ab", ["abcde"].into_iter()), None, "three letters more");
    }

    #[test]
    fn the_tables_are_in_order() {
        assert!(PLAIN.windows(2).all(|two| two[0].0 < two[1].0));
        assert!(MARKS.windows(2).all(|two| two[0].1 < two[1].0) && MARKS.iter().all(|(first, last)| first <= last));
        assert!(crate::letters::UNICODE.starts_with("17."));
    }
}
