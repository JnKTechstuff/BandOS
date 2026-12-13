# DJI Goggles 3 research pack

_Research snapshot: 2026-12-13_

## Scope

Goggles 3 is a research-reference platform for BandOS while the Integra is unavailable. This folder summarizes public work; it does not claim BandOS has validated Goggles 3 hardware.

## Publicly established leads

- Platform code: ZV902 / E3T ZV902.
- Public projects document a Goggles 3-specific root or service-mode path with ADB-related tooling.
- Public analog projects target the internal Sparrow2/C5 radio and a receive-only 5.8 GHz path.
- The exact firmware build is critical. Public analog releases and notes cite specific builds such as 01.00.1400 or 01.00.1600 depending on the project.
- The display, radio, boot, and service paths are model-specific. Goggles 3 is not a drop-in backend for Integra.

## BandOS reuse plan

Reuse as architecture and test-design input:

- capability-based model dispatch;
- read-only identity gating before any model-specific action;
- explicit firmware profiles;
- separate host capture, receiver, radio, and display layers;
- simulator fixtures for supported, unsupported, and refusal states;
- recovery and rollback gates.

Do not copy:

- proprietary firmware or binaries;
- unpublished keys or vendor assets;
- model-specific memory addresses or exploit payloads into Integra code;
- claims of hardware support without live validation.

## Proposed BandOS Goggles 3 adapter boundary

- identity: E3T ZV902;
- transport: separate receiver/service adapter;
- display: receiver/display capability, not Integra Virtual Flight bridge;
- radio: research-only capability until a clean-room implementation is reviewed;
- root: out of scope for the shared simulator and guarded behind a future, explicit hardware adapter.

## Current status

Research reference only. No physical Goggles 3 are available to BandOS for validation.