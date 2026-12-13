<div align="center">

<img src="assets/bandos-logo.jpg" alt="BandOS logo" width="560">

# BandOS

[![Status: concept](https://img.shields.io/badge/status-concept%20%2F%20proof--of--concept-1769ff?style=flat-square)](https://github.com/JnKTechstuff/BandOS)
[![Platform: DJI goggles](https://img.shields.io/badge/platform-DJI%20goggles-0b285d?style=flat-square)](https://github.com/JnKTechstuff/BandOS)

An open runtime and plugin platform for more capable FPV goggles.

</div>

## About

BandOS explores a unified, reversible runtime for DJI goggles. The goal is to preserve the stock digital experience while adding room for analog reception, external video, telemetry, custom OSDs, themes, and community plugins.

The name combines *bandos*—abandoned buildings—with radio bands.

## Features

- Stock-friendly sidecar runtime
- Receive-only analog workflows where supported
- Capability-based plugin APIs
- Themes, overlays, telemetry, and external video
- Rust, Lua, and JavaScript/TypeScript plugin support
- Safe mode, rollback, and recovery paths
- Latency-conscious native video and radio paths
- Hardware-free simulator for plugin development and CI
- Local JSON control API for deterministic test automation

## Developer simulator

BandOS includes a hardware-free simulator with deterministic fixtures, a plugin API, and a local JSON control surface for CI and AI-assisted development. Goggles 2, Goggles 3, N3, and Integra can be modeled as separate capability profiles without physical hardware.

Run the packaged BandOS Simulator app to open its menu. From source, the single
command `python -m bandos_sim.cli` does the same with Python 3.10 or newer; no
extra runtime packages are needed. Load a plugin with `--plugin path/to/plugin.py`.
See the [simulator guide](bandos_sim/README.md).

## Supported hardware

Integra is the first hardware target because it is the only supported goggles platform currently available for hands-on development and validation.

| Device | Target | Status |
| --- | --- | --- |
| DJI Goggles Integra | ZV901 | Primary hands-on target |
| DJI Goggles 3 | ZV902 | Future research target |
| DJI Goggles N3 | ZV300 | Future research target |
| DJI Goggles 2 | ZV900 | Future research target |

Support is declared per exact model, firmware/build, backend, and verified capability set. The non-Integra targets are not considered hardware-validated until the project has access to the devices.

## Status

BandOS is in concept definition, research, and proof-of-concept development. The hardware-free simulator, plugin API foundation, deterministic fixtures, and local control surface are now available for early development. Integra hardware work remains read-only until the device is available for validation.

## Roadmap

- [ ] Map the Integra hardware and firmware safely
- [ ] Establish an Integra recovery and validation workflow
- [ ] Define the portable capability schema
- [x] Build the initial hardware-free simulator
- [x] Add the first plugin API and example plugin
- [x] Add cross-platform standalone build workflow and browser-based menu
- [ ] Prototype Integra display, telemetry, and receive-only radio paths
- [ ] Validate other goggles when hardware becomes available

## Safety

Use BandOS only on hardware you own and are authorized to modify. Follow local radio and aviation regulations. Do not use experimental software for safety-critical flight without appropriate testing and recovery planning.

The project does not redistribute DJI firmware, proprietary libraries, signing keys, calibration secrets, or proprietary assets.

## Contributing

Contributions are welcome in Integra research, API design, simulator work, plugin tooling, device compatibility research, latency measurement, documentation, and safety review.

Please document exact hardware and firmware assumptions and avoid unverified compatibility claims.

## License

BandOS is released under the [MIT License](LICENSE). This license applies only to BandOS-owned code and does not grant permission to redistribute DJI software, firmware, assets, keys, or other proprietary materials.


## Independence

BandOS is an independent, community-developed project. It is not affiliated with, sponsored by, approved by, or endorsed by DJI. DJI and its product names are trademarks of their respective owner and are referenced only to identify compatibility targets.
