// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads JSON (RFC 8259) without a package from elsewhere, and writes texts for it.

use std::collections::BTreeMap;
use std::fmt::Write;

/// Lists inside of lists, at most so deep. The inventory has four.
const DEEPEST: usize = 32;

/// Anything that JSON can hold.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Nothing.
    Null,
    /// Yes or no.
    Yes(bool),
    /// A number. Beyond 2⁵³ it is rounded, as in every browser.
    Number(f64),
    /// Words.
    Text(String),
    /// Several values.
    List(Vec<Value>),
    /// Values with names. Of two with one name the later counts.
    Fields(BTreeMap<String, Value>),
}

impl Value {
    /// The value with this name.
    pub fn field(&self, name: &str) -> Option<&Self> {
        match self {
            Self::Fields(fields) => fields.get(name),
            _ => None,
        }
    }

    /// The words, if it is a text.
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    /// Yes or no, if it is that.
    pub fn yes(&self) -> Option<bool> {
        match self {
            Self::Yes(yes) => Some(*yes),
            _ => None,
        }
    }

    /// The values of a list.
    pub fn list(&self) -> Option<&[Self]> {
        match self {
            Self::List(values) => Some(values),
            _ => None,
        }
    }
}

/// Read a whole text. What cannot be read gives the place of the first byte that does not fit.
pub fn read(text: &str) -> Result<Value, usize> {
    let mut reader = Reader { text, at: 0 };
    let value = reader.value(0);
    reader.blanks();
    match value {
        Some(value) if reader.at == text.len() => Ok(value),
        _ => Err(reader.at),
    }
}

/// A text as JSON has it, with its quotation marks.
#[must_use]
pub fn quoted(text: &str) -> String {
    let mut all = String::from("\"");
    for sign in text.chars() {
        match sign {
            '"' | '\\' => all.extend(['\\', sign]),
            sign if sign < ' ' => {
                // Writing into a text cannot fail.
                let _ = write!(all, "\\u{:04x}", u32::from(sign));
            }
            sign => all.push(sign),
        }
    }
    all.push('"');
    all
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn next(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn blanks(&mut self) {
        while matches!(self.next(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    /// Go on if this comes next.
    fn skip(&mut self, wanted: &str) -> Option<()> {
        // Only whole signs are skipped, so this is never inside of one.
        self.text[self.at..]
            .starts_with(wanted)
            .then(|| self.at += wanted.len())
    }

    fn value(&mut self, depth: usize) -> Option<Value> {
        self.blanks();
        match self.next()? {
            b'"' => self.words().map(Value::Text),
            b'[' if depth < DEEPEST => self.items(depth).map(Value::List),
            b'{' if depth < DEEPEST => self.fields(depth).map(Value::Fields),
            b'-' | b'0'..=b'9' => self.number().map(Value::Number),
            _ => self.named(),
        }
    }

    /// One of the three values that have a name.
    fn named(&mut self) -> Option<Value> {
        let named = [
            ("null", Value::Null),
            ("true", Value::Yes(true)),
            ("false", Value::Yes(false)),
        ];
        named
            .into_iter()
            .find_map(|(name, value)| self.skip(name).map(|()| value))
    }

    fn items(&mut self, depth: usize) -> Option<Vec<Value>> {
        let mut items = Vec::new();
        self.each(b']', |this| {
            items.push(this.value(depth + 1)?);
            Some(())
        })?;
        Some(items)
    }

    fn fields(&mut self, depth: usize) -> Option<BTreeMap<String, Value>> {
        let mut fields = BTreeMap::new();
        self.each(b'}', |this| {
            this.blanks();
            let name = this.words()?;
            this.blanks();
            this.skip(":")?;
            fields.insert(name, this.value(depth + 1)?);
            Some(())
        })?;
        Some(fields)
    }

    /// Read what stands between two brackets, with a comma after each but the last.
    fn each(&mut self, end: u8, mut one: impl FnMut(&mut Self) -> Option<()>) -> Option<()> {
        self.at += 1;
        self.blanks();
        if self.next()? == end {
            self.at += 1;
            return Some(());
        }
        loop {
            one(self)?;
            self.blanks();
            match self.next()? {
                b',' => self.at += 1,
                last if last == end => {
                    self.at += 1;
                    return Some(());
                }
                _ => return None,
            }
        }
    }

    fn digits(&mut self) -> Option<()> {
        let from = self.at;
        while matches!(self.next(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        (self.at > from).then_some(())
    }

    fn number(&mut self) -> Option<f64> {
        let from = self.at;
        let _ = self.skip("-");
        if self.skip("0").is_none() {
            self.digits()?;
        }
        if self.skip(".").is_some() {
            self.digits()?;
        }
        if self.skip("e").or_else(|| self.skip("E")).is_some() {
            let _ = self.skip("+").or_else(|| self.skip("-"));
            self.digits()?;
        }
        self.text[from..self.at].parse().ok()
    }

    fn words(&mut self) -> Option<String> {
        self.skip("\"")?;
        let mut words = String::new();
        loop {
            let sign = self.text[self.at..].chars().next()?;
            match sign {
                '"' => {
                    self.at += 1;
                    return Some(words);
                }
                '\\' => words.push(self.escaped()?),
                sign if sign < ' ' => return None,
                sign => {
                    self.at += sign.len_utf8();
                    words.push(sign);
                }
            }
        }
    }

    /// A sign that is written as `\n` or `\u00e9`.
    fn escaped(&mut self) -> Option<char> {
        let sign = match self.text.as_bytes().get(self.at + 1)? {
            b'u' => return self.coded(),
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            sign @ (b'"' | b'\\' | b'/') => char::from(*sign),
            _ => return None,
        };
        self.at += 2;
        Some(sign)
    }

    /// Four digits behind `\u`, or two times four for a sign that needs them. Half of such a pair is no sign.
    fn coded(&mut self) -> Option<char> {
        let first = self.four()?;
        if !(0xd800..0xdc00).contains(&first) {
            return char::from_u32(first);
        }
        let second = self.four().filter(|second| (0xdc00..0xe000).contains(second))?;
        char::from_u32(0x1_0000 + ((first - 0xd800) << 10) + (second - 0xdc00))
    }

    fn four(&mut self) -> Option<u32> {
        let digits = self.text.get(self.at..self.at + 6)?.strip_prefix("\\u")?;
        if !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        self.at += 6;
        u32::from_str_radix(digits, 16).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_value_is_read() {
        let value =
            read(" {\"a\": [null, true, false, -1.5e2, 0, 2E+1], \"b\": {}, \"c\": [], \"b\": \"x\"}\n").unwrap();
        let numbers = [
            Value::Null,
            Value::Yes(true),
            Value::Yes(false),
            Value::Number(-150.0),
            Value::Number(0.0),
        ];
        assert_eq!(value.field("a").and_then(Value::list).unwrap()[..5], numbers);
        assert_eq!(
            value.field("b").and_then(Value::text),
            Some("x"),
            "the later one counts"
        );
        assert_eq!(value.field("c").and_then(Value::list), Some(&[][..]));
        assert_eq!(
            (value.field("d"), value.text(), value.yes(), value.list()),
            (None, None, None, None)
        );
        assert_eq!((Value::Null.field("a"), Value::Yes(true).yes()), (None, Some(true)));
    }

    #[test]
    fn a_text_may_hold_any_sign() {
        let value = read(r#""\"\\\/\b\f\n\r\t\u00e9\ud83d\ude00é""#).unwrap();
        assert_eq!(value.text(), Some("\"\\/\u{8}\u{c}\n\r\té😀é"));
        assert_eq!(
            read(&quoted("\"\\/\u{8}\n é😀")).unwrap().text(),
            Some("\"\\/\u{8}\n é😀")
        );
    }

    #[test]
    fn what_is_no_json_names_the_place() {
        let wrong = [
            "",
            "nul",
            "tru",
            "[",
            "[1",
            "[1 2]",
            "[1,]",
            "{\"a\"}",
            "{\"a\":1",
            "{a:1}",
            "{\"a\":}",
            "-",
            "1.",
            "1e",
            "01",
            "\"",
            "\"\n\"",
            r#""\x""#,
            r#""\"#,
            r#""\u12""#,
            r#""\u12g4""#,
            r#""\u+123""#,
            r#""\ud83d""#,
            r#""\ud83dabcdef""#,
            r#""\ud83d\u0041""#,
            r#""\ude00""#,
            "1 1",
            "é",
        ];
        for text in wrong {
            assert!(read(text).is_err(), "{text}");
        }
        assert_eq!(read("[1, x]"), Err(4));
    }

    #[test]
    fn a_list_in_a_list_has_an_end() {
        let deep = |depth: usize| "[".repeat(depth) + &"]".repeat(depth);
        assert!(read(&deep(DEEPEST)).is_ok());
        assert!(read(&deep(DEEPEST + 1)).is_err());
        assert!(read(&"[".repeat(1_000_000)).is_err());
        assert!(read(&"{\"a\":".repeat(100_000)).is_err());
    }
}
