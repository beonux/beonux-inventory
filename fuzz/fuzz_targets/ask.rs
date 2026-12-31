// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! No question stops the search, and every answer keeps the rules.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use std::sync::LazyLock;

use beonux_inventory::Search;
use libfuzzer_sys::fuzz_target;

#[path = "../checks.rs"]
#[allow(dead_code, reason = "the other target uses the rest")]
mod checks;

static SAMPLE: LazyLock<Search> = LazyLock::new(checks::sample);

fuzz_target!(|question: &str| checks::ask(question, &SAMPLE));
