<div align="center">

<img src="assets/bandos-logo.svg" alt="BandOS logo" width="560">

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

## Supported hardware

Initial research targets:

| Device | Target | Status |
| --- | --- | --- |
| DJI Goggles 3 | ZV902 | Initial priority |
| DJI Goggles N3 | ZV300 | Initial priority |
| DJI Goggles 2 | ZV900 | Planned |
| DJI Goggles Integra | ZV901 | Research target |

Support is declared per exact model, firmware/build, backend, and verified capability set.

## Status

BandOS is in concept definition, research, and proof-of-concept planning. There are no production releases yet.

## Roadmap

- [ ] Portable capability schema
- [ ] Desktop simulator
- [ ] Plugin hosts and example plugins
- [ ] Read-only device detection
- [ ] Goggles 3/N3 runtime foundations
- [ ] Receive-only analog prototype
- [ ] Goggles 2 and Integra research

## Safety

Use BandOS only on hardware you own and are authorized to modify. Follow local radio and aviation regulations. Do not use experimental software for safety-critical flight without appropriate testing and recovery planning.

The project does not redistribute DJI firmware, proprietary libraries, signing keys, calibration secrets, or proprietary assets.

## Contributing

Contributions are welcome in API design, simulator work, plugin tooling, device compatibility research, latency measurement, documentation, and safety review.

Please document exact hardware and firmware assumptions and avoid unverified compatibility claims.

## License

Project licensing is still being evaluated. Do not assume that BandOS grants permission to redistribute proprietary DJI software, firmware, assets, or keys.
