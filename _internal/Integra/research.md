# DJI Goggles Integra research

_Last updated: 2026-12-13_

## Scope

This document covers DJI Goggles Integra only. Public tooling identifies it as platform ZV901 and USB identity E3T ZV901. Goggles 2 and Goggles 3 are comparative references only.

## Executive conclusion

- A verified stock-firmware path exists for sending H.264 video from a computer to Integra through DJI Virtual Flight over USB.
- No verified public ZV901 persistent-root, ADB-bootstrap, or native analog-video implementation was found.
- Public root and internal-radio analog work exists for Goggles 3 (ZV902) and N3 (ZV300). Goggles 2 is the closest comparison target for Integra, but its root methods are not yet confirmed portable to ZV901.
- BandOS has enough evidence to start safe read-only probing, protocol modeling, and simulator work. It does not yet have enough evidence to implement an Integra root or internal-radio analog backend.

## Established Integra facts

### Identity and USB transport

- Model: DJI Goggles Integra
- Platform code: ZV901
- Identity reply: E3T ZV901
- Main vendor device: VID:PID 2ca3:0020
- Display-bridge interface: MI_04
- Interface class/subclass/protocol: ff/43/01
- Bulk OUT endpoint: 0x04
- Bulk IN endpoint: 0x85
- Public tooling uses a DUML/V1 identity request on command set/id 28/1.
- The device can appear with a generic bus name such as e3t-serial, so model detection must use the identity reply.

### Stock display path

Public projects report that Integra and Goggles 2 accept H.264 from a PC when DJI Virtual Flight is open. This path uses stock firmware, does not require root, and does not write to the goggles.

Public testing also reports:

- Frames around 65 KB or larger can blacken the display until power-off; BandOS must enforce a conservative frame-size guard.
- One public bridge reports Integra testing on firmware 01.09.00.00; firmware variation must be treated as a compatibility variable.
- This is a display transport, not analog support.

## Root-first research plan

### Comparative evidence from Goggles 2

Goggles 2 is the closest known comparison because it shares the ZV900/ZV901 family naming and the same broad stock USB Virtual Flight bridge concept.

Research questions:

- Which Goggles 2 root route was used: ADB exposure, a vendor command channel, an update/recovery weakness, or a physical/debug path?
- Which parts were model-specific: firmware version, boot chain, Android build, SELinux policy, binaries, USB descriptors, and memory layout?
- Did the route create temporary root or persistent changes?
- What recovery procedure and failure modes were documented?

Important rule: do not copy commands, addresses, payloads, or binaries from Goggles 2 into Integra. First establish whether ZV901 exposes the same surface.

### Comparative evidence from Goggles 3

OpenDJI and related projects document Goggles 3 root and internal-radio research. Goggles 3 is a useful second comparison because it demonstrates that DJI goggles can expose a researchable boot/debug path, but it is a different platform.

Research questions:

- Which observations are platform-independent: USB state transitions, identity probing, recovery enumeration, and safe read-only diagnostics?
- Which observations are ZV902-specific: command IDs, boot states, memory addresses, firmware offsets, radio registers, and injected binaries?
- Can the methodology be reproduced without using any Goggles 3 payload on Integra?

### Integra investigation sequence

1. Read-only USB inventory: capture descriptors, interfaces, endpoints, and serial/model identity in cold boot, normal menu, and DJI Virtual Flight.
2. Read-only protocol mapping: record identity, version, and status replies; do not send unverified write, reboot, bootloader, or exploit commands.
3. Firmware/update reconnaissance: record visible firmware versions and official package metadata; do not redistribute or flash proprietary firmware.
4. Debug-surface checks: determine whether ADB, fastboot, recovery, or a diagnostic interface is exposed in any stock state.
5. Hardware/service research: identify SoC, radio module, storage, test pads, and USB routing from teardown or service evidence.
6. Recovery-first design: before any device-changing experiment, document recovery, obtain explicit authorization, and use a reversible test plan.

## Analog feasibility

OpenDJI and AnalG3N show that some DJI goggles contain an internal Sparrow2/C5 radio/SDR path that can support receive-only 5.8 GHz analog experiments. Their published work is tied to N3/G3 platform variants. This is an architectural hypothesis for Integra, not evidence of compatibility.

Before designing an Integra internal-radio driver, we need direct evidence for:

- radio silicon and firmware architecture;
- receive-only raw-I/Q or demodulation access;
- RF range, channel spacing, antennas, and calibration;
- processor-to-radio transport;
- stock diagnostic interfaces;
- display compositor and timing requirements.

Lowest-risk product path:

1. Use an external analog receiver or SDR as the first input.
2. Decode on the host.
3. Send bounded H.264 through the verified stock USB display path.
4. Only then investigate whether Integra's internal radio can replace the external receiver.

## Coding readiness

Ready now:

- ZV901 identity and descriptor parser;
- read-only USB probe;
- Virtual Flight transport simulator;
- frame-size and recovery safety gates;
- external analog-input pipeline design;
- test fixtures and structured logs.

Not ready:

- persistent root installer;
- bootloader or firmware modification;
- Integra internal-SDR driver;
- claims that analog mode works on Integra hardware.

## Safety boundary

- Receive-only research until radio behavior is understood.
- No unauthorized transmission.
- No flight testing with experimental code.
- No redistribution of DJI firmware, keys, proprietary binaries, or extracted user data.
- Any device-changing experiment requires explicit authorization, a recovery plan, and a reversible test design.