# BandOS

![BandOS logo](assets/bandos-logo.svg)

An open-source runtime and plugin platform for DJI goggles, built to make the goggles more extensible while preserving the stock digital experience.

BandOS is a wordplay on *bandos*—abandoned buildings—and radio bands. The project explores a unified interface for digital FPV, analog 5.8 GHz reception, external video, telemetry, custom OSDs, and community plugins.

## What BandOS aims to provide

- A removable sidecar runtime that coexists with the stock goggles software.
- A stock-like interface for plugins, themes, menus, alerts, and overlays.
- Receive-only analog support alongside the existing digital workflow where hardware allows.
- External video and telemetry integrations through a consistent runtime API.
- Capability-based plugins that can run across supported goggles without relying on fragile model checks.
- A device-aware installer and recovery path with an easy return to stock operation.

## Initial hardware focus

Development begins with the E3T family:

- DJI Goggles 3 (`ZV902`)
- DJI Goggles N3 (`ZV300`)
- DJI Goggles 2 (`ZV900`)
- DJI Goggles Integra (`ZV901`)

Support is declared per exact model, firmware/build, backend, and verified feature set. These devices are related, but they are not treated as interchangeable.

## Architecture

BandOS is designed as a persistent, removable sidecar layered over the stock DJI system. Stock services continue to handle the proprietary digital link, pairing, calibration, decoding, recording, and other core functions. BandOS supplies the open runtime, plugin host, capability registry, UI integration, themes, telemetry, external video, and experimental radio backends.

The normal workflow should support enhanced digital mode, analog mode, external video, and a stock bypass mode without requiring a reboot for every transition. On hardware with one shared RF subsystem, digital and analog reception may remain mutually exclusive.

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

- [`_internal/AI_PROJECT_GUIDANCE.md`](AI_PROJECT_GUIDANCE.md) — engineering guidance and implementation context for coding agents.

## Name and visual identity

The BandOS mark combines a simplified abandoned-building silhouette with a radio-band signal accent. It is intentionally flat and geometric rather than styled like an AI product.

## Contributing

Contributions will be welcome as the simulator, capability schema, device research, and plugin examples take shape. Please keep portable APIs separate from device-specific research extensions and document exact hardware and firmware assumptions.

## License

Licensing is still to be selected. Do not assume that the project grants permission to redistribute proprietary DJI software, firmware, assets, or keys.
