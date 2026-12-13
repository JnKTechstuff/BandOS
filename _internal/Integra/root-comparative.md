# Comparative root research: Goggles 2 and Goggles 3

_Reviewed: 2026-12-13_

## Why this matters for Integra

Integra is ZV901 and has no known public root path. Goggles 2 is the closest comparison target by family naming and stock USB/display behavior. Goggles 3 is a second comparison because it has a separate, documented root and radio-research ecosystem. Neither route can be assumed compatible with Integra.

## Goggles 2 / ZV900

Public research identifies a Goggles 2 root path associated with firmware V01.05. The route is described as a DUML/SSID shell-injection path, with a marker under the data partition used to enable the desired USB/ADB composition. Public notes describe it as a temporary or non-flashing style of root in at least some bench tests, but behavior varies by tool and firmware.

Relevant comparative observations:

- ZV900 can expose a diagnostic/rooted USB composition distinct from the stock 2ca3:0020 composition.
- Firmware version gates matter; public tools explicitly target V01.05 and document later-version differences.
- The route depends on model-specific DUML behavior and service scripts.
- Public research warns that the AP module is not equivalent to the accessible radio/Pigeon layer; the layers must be kept separate.
- The existence of a ZV900 route makes it reasonable to investigate whether ZV901 has analogous command families or USB state transitions, but not to send the same sequence.

Safe Integra comparison checklist:

- compare only read-only identity/version responses first;
- inventory whether ZV901 ever exposes a second USB PID or ADB-like interface;
- compare command framing and response structure, not payloads or exploit strings;
- record firmware gates and error behavior;
- stop before any command that changes USB composition, writes a marker, restarts a service, reboots, or alters partitions.

## Goggles 3 / ZV902

OpenDJI and related projects document a different root/debug path for Goggles 3, plus internal Sparrow2 radio work. The public work includes session-root or ADB enablement, temporary injected processes, and model-specific radio/boot-state handling.

Relevant comparative observations:

- Root and analog support are tightly coupled to the exact ZV902 firmware and hardware path.
- USB state transitions and radio-die enumeration are useful things to observe conceptually.
- BootROM, Little Kernel, radio-die, memory-map, and injected-binary details are platform-specific and must not be transplanted to ZV901.
- Goggles 3 evidence proves that a DJI goggles platform can have a recoverable research path; it does not prove that Integra shares it.

## Working hypothesis for Integra

Prioritize the Goggles 2 comparison first:

1. Determine whether ZV901 shares the same broad Android/USB/service architecture as ZV900.
2. Determine whether the stock USB device can enter any additional diagnostic composition.
3. Determine whether the identity/version and DUML framing are shared while command semantics differ.
4. Only after read-only evidence supports the hypothesis, design a non-persistent lab test with a documented recovery path.

Use Goggles 3 as a separate architectural comparison:

- inspect how researchers separated stock USB, debug USB, radio-die, and display paths;
- use its safety discipline, simulator approach, and firmware-matrix methodology;
- do not reuse ZV902 offsets, firmware payloads, radio commands, or binaries.

## Current decision

- Goggles 2 root method: useful comparative lead, medium confidence as a historical ZV900 fact, zero confidence as a ZV901 recipe.
- Goggles 3 root method: useful comparative methodology, high confidence as a ZV902 fact, zero confidence as a ZV901 recipe.
- Integra root: still unproven and must be discovered through read-only enumeration and hardware-specific research.
- Next code allowed: read-only probe, simulator, parser, and evidence logger only.