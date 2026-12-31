<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# 0003. The assistant only chooses

Decided on 31 December 2026.

**Situation.** The offline assistant can understand a question that the plain search does not. It can also state a wrong licence with confidence.

**Decision.** The plain search answers first. The assistant gets the question and the names it found, and may give back only identifiers from that list. Everything else it says is thrown away.

**What follows.** Every fact on the screen comes from the build of the system. Without the assistant, nothing is missing.
