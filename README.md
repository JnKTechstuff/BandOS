<div align="center">

<img src="assets/bandos-logo.svg" alt="BandOS logo" width="560">

# BandOS

### An open runtime for more capable FPV goggles

[![Status: concept](https://img.shields.io/badge/status-concept%20%2F%20proof--of--concept-d9a441?style=flat-square)](https://github.com/JnKTechstuff/BandOS)
[![Platform: DJI goggles](https://img.shields.io/badge/platform-DJI%20goggles-10252b?style=flat-square)](https://github.com/JnKTechstuff/BandOS)
[![Focus: analog + digital](https://img.shields.io/badge/focus-analog%20%2B%20digital-5fc4b7?style=flat-square)](https://github.com/JnKTechstuff/BandOS)

BandOS is an open-source runtime and plugin platform for DJI goggles. It is designed to extend the stock digital experience with analog reception, external video, telemetry, custom OSDs, themes, and community-built plugins.

</div>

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

## Supported hardware

Initial research targets the E3T family:

| Device | Internal target | Status |
| --- | --- | --- |
| DJI Goggles 3 | `ZV902` | Initial priority |
| DJI Goggles N3 | `ZV300` | Initial priority |
| DJI Goggles 2 | `ZV900` | Planned |
| DJI Goggles Integra | `ZV901` | Research target |

Compatibility is determined by exact model, firmware/build identity, backend version, and verified capabilities. Related devices are not assumed to be interchangeable.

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

The runtime aims to support enhanced digital, analog, external-video, safe-mode, and stock-bypass workflows. On hardware with a shared RF subsystem, digital and analog reception may remain mutually exclusive.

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

## Safety and legal notes

BandOS is experimental software for hardware that you own and are authorized to modify. Follow local radio regulations and aviation rules. Do not use experimental software for safety-critical flight without appropriate testing and recovery planning.

The project does not redistribute DJI firmware, proprietary libraries, signing keys, calibration secrets, or proprietary assets. Firmware updates may invalidate compatibility.

## Contributing

Contributions will be welcome as the simulator, API schema, device research, and plugin examples mature. Good starting points include:

- API and capability design
- Simulator backends and test fixtures
- Plugin examples and developer tooling
- Latency measurement
- Device compatibility research
- Documentation and safety review

Please document exact hardware and firmware assumptions, keep portable APIs separate from device-specific work, and avoid adding unverified compatibility claims.

## License

Project licensing is still being evaluated. Do not assume that BandOS grants permission to redistribute proprietary DJI software, firmware, assets, or keys.

## Acknowledgements

BandOS is informed by open research and community work in FPV goggles, embedded Linux, radio experimentation, and plugin systems. References will be added as individual components and licenses are reviewed.
