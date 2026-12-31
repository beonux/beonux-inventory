<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# How the pieces fit

```mermaid
flowchart LR
    BUILD["<b>System build</b><br/>inventory.json"]:::ingress
    READ["<b>Strict reading</b><br/>Refuses the unknown"]:::security
    RULES["<b>One set of rules</b><br/>docs/RULES.md"]:::storage
    ASK["<b>Two programs</b><br/>src/ and web/"]:::control
    BUILD --> READ
    READ --> ASK
    RULES -.-> ASK
    classDef ingress fill:#E8F0FE,stroke:#1D4ED8,stroke-width:2px,color:#0F172A
    classDef control fill:#FEF3E2,stroke:#9A4A00,stroke-width:2px,color:#0F172A
    classDef security fill:#E7F6EC,stroke:#166534,stroke-width:2px,color:#0F172A
    classDef storage fill:#EEF2F6,stroke:#334155,stroke-width:2px,color:#0F172A
```

Figure 1. The way of the list, from the build of the system to an answer.

**Legend:** blue is what comes from outside, green is a check, grey is what we keep, amber is what does the work. A solid line is the way of the data, a dotted line is what the programs follow.

**Terms & units:** JSON: a common way to write data as text. Rules: what a search word may match, and how answers are ordered.

## The data

A list holds about a thousand parts. Each has a name, a licence, a source and a few sentences, in English and French. A program reads the whole list once and keeps it in memory. While it reads, it folds every text to small letters without accents. A question looks at every part, so there is no index that could go stale.

## Two programs, one set of answers

A browser cannot run the Rust library without a second kind of file, and Beonux has no browser at hand. So the search exists twice: `web/search.js` for the website, and `src/` for the system. Both follow [the rules](RULES.md). [The questions](../tests/questions.json) come with the answers that both must give, and `make compare` asks both ten thousand random ones.

| File | What it does |
| :--- | :--- |
| `src/json.rs`, `src/inventory.rs` | Read the list, and refuse one that is not whole |
| `src/letters.rs` | Folds letters. `scripts/make_letters.py` writes it |
| `src/words.rs`, `web/words.toml` | Words that mean the same |
| `src/search.rs`, `web/search.js` | Weigh and order the parts |
| `src/main.rs` | Reads questions from its input and answers in JSON |
| `web/parts_list.py` | Makes the smaller list for the website |

[The records of decisions](adr/README.md) say why it is so.
