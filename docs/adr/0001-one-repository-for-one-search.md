<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# 0001. One repository for one search

Decided by the owner on 31 December 2026.

**Situation.** The website and System Settings both search what Beonux is made of. One runs JavaScript, the other Rust. Two copies of the rules would drift apart.

**Decision.** The rules, the words and the questions with their answers live here. Both programs live here too, and both must give the same answers to the same questions.

**What follows.** A new rule is one change in one place. The website takes the files at a fixed commit and checks that they are unchanged.
