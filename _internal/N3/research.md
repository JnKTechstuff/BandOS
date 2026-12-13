# DJI Goggles N3 research pack

_Research snapshot: 2026-12-13_

## Scope

N3 is a secondary research-reference platform. The user said M3 in the request; this folder assumes N3 is intended.

## Publicly established leads

- Platform code: ZV300 / E3T ZV300.
- OpenDJI documents a firmware-specific root path and an internal Sparrow2 SDR/analog research path.
- Public notes cite N3 firmware 01.00.0900 for live root and raw-I/Q research.
- N3 is explicitly handled as a separate model in public tooling and is not treated as a drop-in Goggles 3 receiver.
- Later firmware versions may change or sanitize the documented behavior.

## BandOS reuse plan

Use N3 work to influence:

- firmware matrix design;
- read-only model gating;
- radio capability abstraction;
- raw-I/Q versus decoded-video separation;
- explicit refusal behavior when a firmware profile is unknown;
- simulator scenarios for model mismatch and unsupported paths.

Do not copy:

- exploit wire payloads into shared code;
- device-specific addresses, binaries, or boot scripts;
- firmware images, keys, or vendor assets;
- a N3 analog claim into Integra or Goggles 3.

## Proposed BandOS N3 adapter boundary

- identity: E3T ZV300;
- transport: separate N3 diagnostic/SDR adapter;
- radio: research-only and firmware-gated;
- analog: receive-only research capability;
- persistence: never part of the shared simulator or generic plugin API.

## Current status

Research reference only. No physical N3 is available to BandOS for validation.