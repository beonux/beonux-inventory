// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Search everything that Beonux is made of.
//!
//! [`Inventory::read`] takes `inventory.json`, which lies in every Beonux. [`Search`] learns its words in one
//! language and answers questions. It opens no file, uses no network and keeps nothing.
//!
//! ```
//! use beonux_inventory::{Filters, Inventory, Language, Search};
//!
//! let text = include_str!("../tests/inventory.json");
//! let search = Search::new(&Inventory::read(text)?, Language::English);
//! let found = search.find("passwrod", &Filters::default());
//! assert_eq!(found[0].part.id, "package/cryptsetup");
//! # Ok::<(), beonux_inventory::Fault>(())
//! ```

mod inventory;
mod json;
mod letters;
#[cfg(test)]
mod questions;
mod search;
mod table;
mod words;

pub use inventory::{Fault, Inventory, Part, Said};
pub use json::quoted;
pub use search::{Choices, Filters, Search, Shown};
pub use table::Language;
