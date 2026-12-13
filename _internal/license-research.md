# BandOS license research

_Reviewed: 2026-12-13_

## Recommendation

The project owner selected the MIT License for BandOS-owned source code.

Apache-2.0 remains permissive for commercial and closed-source use, allows modification and redistribution, and includes an explicit patent grant. That is useful for a hardware-adjacent platform intended to attract vendors, plugin authors, and commercial adopters.

## Alternative

MIT is also a strong option when the absolute shortest and simplest license is the priority. It has very low adoption friction and is used by nearby projects such as OpenDJI and wtfos. Its main disadvantage for a platform project is that it has no explicit patent grant.

## Proposed policy

- BandOS core, simulator, SDK, and original tooling: Apache-2.0.
- Developer plugins: plugin author chooses a compatible license; the simulator must expose plugin license metadata.
- Third-party code: retain its original license and copyright notices; do not fold it into BandOS-owned files without review.
- DJI official software, firmware, keys, proprietary binaries, or extracted vendor assets: not included.
- Protocol observations, clean-room implementations, and factual interoperability notes: document sources and avoid copying vendor implementation code.
- Logos and trademarks: separate from source-code licensing; do not imply DJI endorsement.
- Every release: include LICENSE, NOTICE, and a generated third-party attribution inventory.

## Compatibility notes

Apache-2.0 BandOS code can be used by permissive, proprietary, and most open-source plugin projects. Copyleft plugins can remain separate plugins; the simulator and SDK should not impose a copyleft license on plugin authors.

Before the first public software release, confirm the final license with the project owner and add the complete standard license text. This document is research and planning, not legal advice.

## Decision recorded

MIT was selected for the project on 2026-12-13. The repository now includes the standard MIT license text. Third-party code and optional plugins must retain their own license boundaries.
