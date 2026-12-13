# Integra research sources

_Last reviewed: 2026-12-13_

## Primary technical sources

1. AndriiShramko/shramko-goggles-link — architecture
   https://github.com/AndriiShramko/shramko-goggles-link/blob/main/docs/ARCHITECTURE.md
   - ZV901 identity mapping, USB interface MI_04, endpoints, and the stock Integra/Goggles 2 no-root bridge path.

2. AndriiShramko/shramko-goggles-link — Integra model plan
   https://github.com/AndriiShramko/shramko-goggles-link/blob/main/docs/wip/train-plan/t4-integra-models.md
   - H.264 over DJI Virtual Flight, no writes to stock goggles, frame-size warning, and separation from the Goggles 3 path.

3. AndriiShramko/shramko-goggles-link — Integra measurement notes
   https://github.com/AndriiShramko/shramko-goggles-link/blob/main/docs/wip/168-integra.md
   - Host-side Integra capture experiments and identity gating; explicitly distinguishes host capture from changes on the goggles.

4. Ammaar-Alam/goggles-bridge
   https://github.com/Ammaar-Alam/goggles-bridge
   - Stock USB display bridge for Goggles 2 and Integra; identifies Integra as E3T ZV901; reports testing on firmware 01.09.00.00.

5. LAP87/OpenDJI
   https://github.com/LAP87/OpenDJI
   - Open research for N3/G3 root and internal Sparrow2/analog work. Methodology and architecture reference, not evidence of Integra support.

6. 0x796935/AnalG3N
   https://github.com/0x796935/AnalG3N
   - G3/N3 analog research and demodulation reference; not an Integra implementation.

## Broader-web findings

- Google search on 2026-12-13 for DJI Goggles Integra root analog FPV surfaced an overview stating that Integra has no currently known working public root or native analog FPV mod.
- Indexed FPV community snippets repeatedly described Integra as not currently analog-compatible and recommended Goggles 2/V2 for rootable or analog-oriented work.
- One review snippet claimed Integra has an analog input port. This conflicts with multiple technical/community results and is marked unverified; it is excluded from design decisions.
- Direct Reddit search was attempted but the research browser was blocked by network security. Reddit content was not treated as directly verified.

## Confidence

- High: repeated model identity, USB transport, and stock Virtual Flight bridge behavior across multiple technical projects.
- Medium: absence of a public ZV901 root or analog implementation after public GitHub and indexed community searches.
- Low: Integra internal radio, SoC, boot chain, and analog capability before inspecting the user's actual unit.
- Rejected as design input: isolated conflicting review snippets without reproducible evidence.

## Comparative root references

- fpv-wtf/margerine — https://github.com/fpv-wtf/margerine
  - Historical root/ADB-enabler project for older DJI FPV Goggles V1/V2, useful as background for the older family but not an Integra route.

- LAP87/OpenDJI ZV900 recon — https://github.com/LAP87/OpenDJI/blob/main/findings/root-and-security/zv900-goggles2-recon.md
  - Documents the Goggles 2/ZV900 SSID-injection research lead, firmware-specific behavior, and the distinction between temporary root and persistent modification.

- LAP87/OpenDJI findings index — https://github.com/LAP87/OpenDJI/blob/main/findings/README.md
  - Tracks ZV900 firmware research, root targets, and the separate ZV300/ZV902 research lines.

- unRealityWorks/OpenG2 — https://github.com/unRealityWorks/OpenG2
  - ZV900-only root and USB/ADB composition research; useful for comparing model-gated behavior, not for direct reuse on ZV901.
