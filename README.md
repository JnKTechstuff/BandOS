<div align="center">

<img src="assets/bandos-logo.jpg" alt="BandOS logo" width="560">

# BandOS

[![Status: concept](https://img.shields.io/badge/status-concept%20%2F%20proof--of--concept-1769ff?style=flat-square)](https://github.com/JnKTechstuff/BandOS)
[![Platform: DJI goggles](https://img.shields.io/badge/platform-DJI%20goggles-0b285d?style=flat-square)](https://github.com/JnKTechstuff/BandOS)

An independent desktop app and open plugin platform for FPV goggles.

</div>

## About

BandOS is building a unified runtime for DJI goggles, with analog reception, external video, telemetry, custom OSDs, and community plugins as long-term goals. The project is early-stage; no on-device installer is released yet.

The name combines *bandos*—abandoned buildings—with radio bands.

## Desktop app

- Live, read-only USB discovery for possible DJI devices
- A built-in simulator for rapid plugin iteration
- Local Rhai plugins that load when the app opens
- A free, GitHub-backed plugin catalog with model filters, sorting, and community ratings
- App settings backup and restore
- Read-only USB report export and offline identity capture parsing

The app is written in Rust. Download the build for your operating system from
[GitHub Actions](https://github.com/JnKTechstuff/BandOS/actions/workflows/build-simulator.yml),
or run it from source with `cargo run --manifest-path app/Cargo.toml`.
See the [plugin publishing guide](docs/plugin-publishing.md) to list a plugin.

## Developer simulator

The Rust app includes the everyday plugin simulator. The earlier
[Python simulator](bandos_sim/README.md) remains available as a research and
automation reference; using the desktop app does not require Python.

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

BandOS is in research and proof-of-concept development. USB detection is a host-side hint, not proof of model or compatibility. Installation, on-device plugin management, device backup, and stock recovery will be enabled only after hardware validation.

## Roadmap

- [ ] Map the Integra hardware and firmware safely
- [ ] Establish an Integra recovery and validation workflow
- [ ] Define the portable capability schema
- [x] Build a Rust desktop app with a hardware-free simulator
- [x] Add local plugin loading and a GitHub-backed community catalog
- [ ] Validate installation, device backup, and recovery on Integra hardware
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
