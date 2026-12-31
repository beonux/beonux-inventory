<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# 0002. The person asks for a newer list

Decided by the owner on 31 December 2026.

**Situation.** The parts of a computer change only with a new version of Beonux. A newer list can still say what the next version brings.

**Decision.** The list in the image always works, without the internet. A newer one is fetched when a person presses a button. It is a file of the release, covered by the same signatures as the update.

**What follows.** Beonux sends no request for it by itself. If the signature is wrong or the network is missing, the installed list stays.
