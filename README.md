# BandOS

### An open runtime for more capable FPV goggles

![BandOS logo](assets/bandos-logo.svg)

[![Status: concept](https://img.shields.io/badge/status-concept%20%2F%20proof--of--concept-d9a441?style=flat-square)](https://github.com/JnKTechstuff/BandOS)
[![Platform: DJI goggles](https://img.shields.io/badge/platform-DJI%20goggles-10252b?style=flat-square)](https://github.com/JnKTechstuff/BandOS)
[![Focus: analog + digital](https://img.shields.io/badge/focus-analog%20%2B%20digital-5fc4b7?style=flat-square)](https://github.com/JnKTechstuff/BandOS)

BandOS is an open-source runtime and plugin platform for DJI goggles. It is designed to extend the stock digital experience with analog reception, external video, telemetry, custom OSDs, themes, and community-built plugins.

## Why BandOS?

FPV goggles are powerful, but their software is often closed, device-specific, and difficult to extend. BandOS explores a unified, reversible runtime that keeps the stock experience intact while making new capabilities easier to build, test, and share.

The name is a wordplay on *bandos*—abandoned buildings—and radio bands: the project is about exploring overlooked hardware and opening new bands of possibility.

## Highlights

- **Stock-friendly by design** — a removable sidecar runtime that preserves normal DJI Digital operation.
- **Analog support** — receive-only 5.8 GHz analog workflows where the hardware and firmware support them.
- **One plugin model** — capability-based APIs for display, input, video, radio, telemetry, sensors, themes, and storage.
- **Multiple plugin languages** — Rust for systems work, Lua for accessible scripting, and JavaScript/TypeScript through QuickJS-NG.
- **External video and telemetry** — a consistent foundation for future sources and integrations.
- **Recovery first** — safe mode, watchdog behavior, rollback, and a clear path back to stock operation.
- **Latency-conscious** — real-time paths stay native and bounded; plugins do not block video or radio work.

## Initial hardware focus

Development begins with the E3T family:

- DJI Goggles 3 (`ZV902`)
- DJI Goggles N3 (`ZV300`)
- DJI Goggles 2 (`ZV900`)
- DJI Goggles Integra (`ZV901`)

Support is declared per exact model, firmware/build, backend, and verified feature set. These devices are related, but they are not treated as interchangeable.

## How it works

BandOS is designed as a persistent but removable sidecar over the stock goggles software:

    Stock DJI system
    ├── Digital link, pairing, calibration, decode, recording
    └── BandOS runtime
        ├── Supervisor and recovery
        ├── Capability registry
        ├── Plugin host
        ├── Themes and overlays
        ├── External video manager
        └── Receive-only radio backends

The normal workflow should support enhanced digital mode, analog mode, external video, and a stock bypass mode without requiring a reboot for every transition. On hardware with one shared RF subsystem, digital and analog reception may remain mutually exclusive.

## Project status

BandOS is in concept definition, research, and proof-of-concept planning. Early milestones focus on:

1. A portable capability schema and desktop simulator.
2. Safe plugin hosting and example plugins.
3. Read-only device detection and compatibility reporting.
4. Validated foundations for Goggles 3 and N3.
5. Latency measurement and recovery testing before broader hardware work.

There are no production releases yet. Hardware and firmware support will be published only after device-specific validation.

## Roadmap

- [ ] Define the portable API and capability model
- [ ] Build the desktop simulator
- [ ] Add Lua and JavaScript plugin hosts
- [ ] Create example themes, overlays, and diagnostics
- [ ] Implement read-only device and firmware detection
- [ ] Validate shared Goggles 3/N3 runtime foundations
- [ ] Prototype receive-only analog workflows
- [ ] Expand support to Goggles 2 and Integra
- [ ] Publish the plugin SDK and compatibility tooling

## Runtime and plugins

The portable API is capability-based and is intended to support:

- Rust for systems and performance-sensitive components
- Lua for approachable community scripting
- JavaScript/TypeScript through QuickJS-NG
- Native Rust/C/C++ extensions for privileged DSP, IQ, video, and display work

Planned API areas include display, input, video, receive-only radio controls, sensors, telemetry, storage, themes, DVR state, and lifecycle events.

## Project status

BandOS is in concept definition, research, and proof-of-concept planning. Early work focuses on read-only research, a portable core and simulator, shared Goggles 3/N3 foundations, and carefully validated device-specific backends.

Hardware modification, firmware hooks, analog reception, and experimental integrations are expected to be device- and firmware-specific. Use only hardware and software you own, follow applicable laws and radio regulations, and keep safety-critical stock warnings visible.

## Documentation

- [`AI_PROJECT_GUIDANCE.md`](AI_PROJECT_GUIDANCE.md) — engineering guidance and implementation context for coding agents.

## Name and visual identity

The BandOS mark combines a simplified abandoned-building silhouette with a radio-band signal accent. It is intentionally flat and geometric rather than styled like an AI product.

## Safety and legal notes

BandOS is experimental software for hardware that you own and are authorized to modify. Follow local radio regulations and aviation rules. Do not use experimental software for safety-critical flight without appropriate testing and recovery planning.

The project does not redistribute DJI firmware, proprietary libraries, signing keys, calibration secrets, or proprietary assets. Firmware updates may invalidate compatibility.

## Contributing

Contributions will be welcome as the simulator, capability schema, device research, and plugin examples take shape. Please keep portable APIs separate from device-specific research extensions and document exact hardware and firmware assumptions.

## License

Licensing is still to be selected. Do not assume that the project grants permission to redistribute proprietary DJI software, firmware, assets, or keys.

## Acknowledgements

BandOS is informed by open research and community work in FPV goggles, embedded Linux, radio experimentation, and plugin systems. References will be added as individual components and licenses are reviewed.
