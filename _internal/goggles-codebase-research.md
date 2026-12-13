# DJI goggles codebase and UI comparison

_Reviewed: 2026-12-13_

## Conclusion

Public evidence supports a shared product family and some shared protocol/component patterns, but does not prove that Integra, Goggles 2, Goggles 3, and N3 run one common codebase.

The safe engineering assumption is:

- reuse concepts and capability schemas;
- compare public USB identities, interfaces, and behavior;
- keep model-specific adapters;
- never assume a UI similarity means firmware, boot chain, radio, or display code is interchangeable.

## What appears shared

- All four are identified by the E3T/ZV platform family naming used in public tools.
- Public research maps ZV900 to Goggles 2, ZV901 to Integra, ZV902 to Goggles 3, and ZV300 to N3.
- ZV900 and ZV901 share the clearest public stock USB/display relationship: the same stock VID:PID family, MI_04 display path, and DJI Virtual Flight H.264 workflow.
- Public research observes common DUML/V1-style identity and version concepts.
- The products have similar user-facing FPV workflows and overlapping display/telemetry concepts.
- Some public research points to Android/Bionic-era similarities in the broader goggles ecosystem.

## What is demonstrably different

- ZV900/ZV901 are treated as a stock bridge path with no ADB in the documented USB profile.
- ZV902 has a distinct receiver path and can expose a service-mode ADB composition; public root and radio work targets this model specifically.
- ZV300/N3 has a separate root and Sparrow2 research line, with its own firmware gates and command handling.
- Public tools dispatch different models to different paths and explicitly refuse or limit unsupported combinations.
- Firmware version gates, USB composition, radio access, boot states, and display integrations are model-specific.

## Implication for BandOS

BandOS should provide one portable plugin API above model-specific backends:

- common concepts: device identity, connection, display, telemetry, radio capabilities, events, recovery;
- per-model adapters: USB transport, firmware gates, display path, radio path, and recovery;
- capability discovery at runtime;
- simulator fixtures for each model, including refusal and unsupported states;
- no cross-model command reuse without evidence.

## Research sources

- https://github.com/AndriiShramko/shramko-goggles-link/blob/main/orchestrator/device_profiles.py
- https://github.com/AndriiShramko/shramko-goggles-link/blob/main/docs/ARCHITECTURE.md
- https://github.com/AndriiShramko/shramko-goggles-link/blob/main/docs/wip/train-plan/t4-integra-models.md
- https://github.com/LAP87/OpenDJI/blob/main/findings/LEXICON.md
- https://github.com/LAP87/OpenDJI

These are public research sources. BandOS does not include DJI proprietary code, firmware, keys, or vendor assets.