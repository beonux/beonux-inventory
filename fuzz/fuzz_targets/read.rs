// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! No file, right or wrong, stops the program.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../checks.rs"]
#[allow(dead_code, reason = "the other target uses the rest")]
mod checks;

fuzz_target!(|text: &str| checks::read(text));
