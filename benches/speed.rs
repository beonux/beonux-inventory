// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long the search takes with some ten thousand parts, ten times what Beonux has. It fails above a limit.

use std::hint::black_box;
use std::time::{Duration, Instant};

use beonux_inventory::{Filters, Inventory, Language, Search};

/// The middle one of several runs.
fn middle(runs: usize, mut work: impl FnMut()) -> Duration {
    let mut times: Vec<_> = (0..runs)
        .map(|_| {
            let began = Instant::now();
            work();
            began.elapsed()
        })
        .collect();
    times.sort_unstable();
    times[runs / 2]
}

/// The parts of the sample, so many times, each time with other ids.
fn large(times: usize) -> String {
    let sample = include_str!("../tests/inventory.json");
    let (head, rest) = sample.split_at(sample.find("\"parts\"").unwrap());
    let list = &rest[rest.find('[').unwrap() + 1..rest.rfind(']').unwrap()];
    let copies: Vec<_> = (0..times)
        .map(|copy| list.replace("\"id\": \"", &format!("\"id\": \"{copy}/")))
        .collect();
    format!("{head}\"parts\": [{}]}}", copies.join(","))
}

fn main() {
    let mut slow = 0;
    let mut hold = |name: &str, limit: Duration, took: Duration| {
        println!(
            "{name:<28} {:>9.3} ms, limit {:>5} ms",
            took.as_secs_f64() * 1000.0,
            limit.as_millis()
        );
        slow += usize::from(took > limit);
    };
    // As many parts as Beonux has, from the text to the first answer: what a program does that starts for one question.
    let text = large(15);
    let took = middle(21, || {
        let search = Search::new(&Inventory::read(&text).unwrap(), Language::English);
        black_box(search.find("wifi", &Filters::default()).len());
    });
    hold("read 1,020 parts and ask", Duration::from_millis(100), took);
    let search = Search::new(&Inventory::read(&large(150)).unwrap(), Language::English);
    println!("{} parts", search.parts().len());
    for question in [
        "",
        "l",
        "li",
        "wifi",
        "photos",
        "passwrod",
        "mit rust",
        "zzzzqq",
        "david tolnay",
    ] {
        let took = middle(101, || {
            black_box(search.find(question, &Filters::default()).len());
        });
        hold(&format!("\"{question}\""), Duration::from_millis(16), took);
    }
    let took = middle(101, || {
        black_box(search.choices("", &Filters::default()));
    });
    hold("every choice", Duration::from_millis(50), took);
    assert_eq!(slow, 0, "too slow");
}
