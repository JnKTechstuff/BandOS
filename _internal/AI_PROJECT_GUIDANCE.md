---
title: "Unified DJI Goggles Runtime — AI Project Brief"
working_name: "OpenGoggles Runtime (provisional; verify name availability before public launch)"
document_type: "single-file engineering handoff / product and architecture specification"
status: "concept definition; research and proof-of-concept stage"
date: "2026-12-13"
target_readers:
  - "Codex or another coding agent"
  - "FPV firmware and reverse-engineering developers"
  - "Rust, embedded Linux, DSP, Lua, and JavaScript contributors"
---

# Unified DJI Goggles Runtime — Project Brief

## 0. Executive directive

Build an open-source, low-latency runtime and plugin platform **on top of the stock DJI goggles operating system**. Do not attempt to replace or reimplement DJI's complete digital radio/video stack. Preserve normal DJI Digital operation and add a unified, stock-like interface for plugins, custom OSD/UI, analog 5.8 GHz reception, external video, telemetry, and future features.

The user experience should feel like one enhanced operating environment:

- Power on normally into a DJI-like interface.
- Continue using all supported DJI aircraft/air units and stock digital functionality.
- Run portable community plugins.
- Customize themes, icons, menus, warnings, fonts, and OSD where technically possible.
- Switch between DJI Digital and Analog without rebooting where the hardware permits.
- Enter a completely stock bypass mode through a boot gesture, watchdog fallback, or USB recovery.
- Use one Windows/Linux installer that detects the goggles and firmware, then selects the correct device-specific installation package.

The platform is unified at the API, runtime, package, UI, and installer levels. Bootstrapping, patching, firmware offsets, display hooks, and radio implementations remain device- and firmware-specific.

## 1. Target hardware

Initial scope starts with modern E3T-based DJI goggles:

| Consumer model | Internal target | Hardware family | Expected radio/backend family | Priority |
|---|---|---|---|---:|
| DJI Goggles Integra | `ZV901` | E3T | P1/older radio architecture; verify on hardware | 1 |
| DJI Goggles 3 | `ZV902` | E3T | Sparrow2/C5 | 2 |
| DJI Goggles N3 | `ZV300` | E3T | Sparrow2/C5 | 2 |
| DJI Goggles 2 | `ZV900` | E3T | P1/older radio architecture | 3 |

Rationale:

- Integra is the first hands-on target because it is the only supported goggles platform currently available to the project for physical testing.
- Integra is the largest current uncertainty because there is not yet a broadly validated public ZV901 root/bootstrap path for the latest firmware. The project will establish its own read-only research, validation, recovery, and compatibility process.
- Public research on G3/N3 and Goggles 2 may inform portable design, but it must not be treated as Integra validation or as a substitute for testing hardware the project does not own.
- Other goggles remain simulator/research targets until physical devices become available.

Never treat the four products as interchangeable. Compatibility must be declared by exact model, firmware/build identity, backend version, and verified feature set.

## 2. Core architectural decision

### 2.1 Chosen design

Use a persistent but removable **sidecar runtime** layered over the stock DJI system:

```text
DJI boot chain and stock Linux/Bionic userspace
├── Stock DJI services
│   ├── DJI radio/link management
│   ├── hardware video decode
│   ├── pairing and calibration
│   ├── recording/playback
│   └── stock UI and display path
└── OpenGoggles Runtime
    ├── supervisor/watchdog
    ├── capability registry
    ├── unified plugin host
    ├── device/firmware backend
    ├── overlay and theme integration
    ├── video-source manager
    ├── receive-only radio abstraction
    └── recovery/uninstall agent
```

### 2.2 Rejected primary designs

Do not make these the default strategy:

1. **Complete clean-room replacement OS:** impractical because retaining DJI support would require reproducing or illegally redistributing proprietary link, calibration, pairing, codec, and radio components.
2. **Blind universal binary patch:** firmware layouts and offsets differ; the installer must select an exact target package.
3. **Reboot-required dual boot as the normal workflow:** too slow for field use and creates more boot-chain/recovery risk.
4. **Routing DJI video through the plugin runtime:** unacceptable latency and reliability risk.

Dual boot or a recovery partition may be explored later, but the normal runtime must coexist with the stock system.

## 3. Required operating modes

| Mode | Stock DJI services | Open runtime | Video/radio state |
|---|---|---|---|
| Stock Bypass | Untouched | Not loaded | Normal DJI Digital |
| Safe Mode | Normal | Core only; third-party plugins disabled | Normal DJI Digital |
| Enhanced Digital | Normal | UI, themes, overlays, telemetry plugins | Normal DJI Digital |
| Analog | Paused only where required | UI plus native analog backend | Analog receive-only |
| External Video | Preserved/suspended as backend requires | UI plus USB/network video backend | External source |

The runtime stays active while switching between Enhanced Digital, Analog, and External Video. On a single RF subsystem, DJI Digital and analog SDR reception may be mutually exclusive; the requirement is **no reboot**, not necessarily simultaneous reception.

Mode transitions must be transactional:

1. Validate requested target mode and capabilities.
2. Quiesce only the required services.
3. Save enough state to restore stock operation.
4. Start the target backend.
5. Confirm a display/radio heartbeat.
6. Commit the transition or automatically roll back.

Returning to DJI Digital must restore the stock radio service, display source, decoder path, recording behavior, and normal pairing/link behavior.

## 4. Stock-style interface and theming

The default theme should intentionally resemble the stock DJI design so the platform feels native rather than bolted on. Do not copy or redistribute proprietary DJI assets. Instead:

- Reuse existing on-device assets only through runtime references when legally and technically appropriate.
- Provide original open assets that match the general visual language: spacing, hierarchy, restrained color palette, icon weight, and menu behavior.
- Extend existing DJI menus where hooks are reliable; otherwise add a visually compatible OpenGoggles settings panel.
- Keep a prominent one-action return to the stock DJI interface.
- Allow theme plugins to change icons, colors, fonts, wallpapers, alert styles, and OSD presentation.
- Preserve critical stock warnings and never permit ordinary themes to hide safety-critical alerts.

The UI must clearly distinguish stock-derived information, open-runtime status, and experimental radio features.

## 5. Language and runtime stack

### 5.1 Systems code

Use **Rust** for:

- desktop installer and device detection;
- shared on-device supervisor;
- capability registry and plugin manager;
- IPC and shared-memory transport;
- package verification;
- most display, sensor, telemetry, and radio backends;
- native analog DSP where Rust performs adequately;
- simulator and test tooling.

Use minimal C where required for:

- existing vendor/OpenDJI hook compatibility;
- `LD_PRELOAD`/symbol interposition shims;
- firmware or Cortex-M7 hooks already implemented in C;
- extremely hardware-specific code where the available toolchain or prior art makes C safer initially.

Keep C shims narrow. Move policy and portable behavior into Rust.

### 5.2 Plugin languages

Support three plugin tiers:

1. **Lua 5.4:** primary initial community language, especially suitable for FPV users familiar with transmitter scripting.
2. **JavaScript through QuickJS-NG:** first-class secondary runtime; publish TypeScript declarations and encourage TypeScript authoring compiled to JavaScript.
3. **Native Rust/C/C++:** privileged performance tier for IQ, DSP, video, and display-critical work.

The canonical API must not be defined by Lua or JavaScript. Define it in a machine-readable interface schema and generate Lua, TypeScript/JavaScript, Rust, and C bindings.

Lua/JavaScript may control features and submit display commands. They must never process stock video frames, raw IQ streams, or block radio/display threads.

## 6. Plugin API design

### 6.1 API families

Portable namespaces:

```text
goggles.system.*       device identity, battery, temperature, notifications
goggles.display.*      overlays, full-frame sinks, refresh/timing capabilities
goggles.input.*        normalized buttons, touch, gestures, action bindings
goggles.video.*        decoder sessions, source selection, scale/present services
goggles.radio.*        receive-only tune, RSSI, scan, samples, antenna capabilities
goggles.sensors.*      IMU, head pose, proximity where available
goggles.telemetry.*    normalized DJI/link/flight data where discoverable
goggles.storage.*      sandboxed plugin data and settings
goggles.theme.*        icons, fonts, colors, layout extensions
goggles.dvr.*          recording status and supported controls
goggles.lifecycle.*    plugin start/stop/suspend/mode-change events
```

Explicit hardware research extensions:

```text
dji.sparrow2.*
dji.p1.*
dji.zv300.*
dji.zv900.*
dji.zv901.*
dji.zv902.*
```

Portable plugins should avoid hardware namespaces. Research plugins may request them explicitly and must be labeled as device-specific.

### 6.2 Capability negotiation

Capabilities, not model-name conditionals, control portable plugin behavior. Example capabilities:

```text
display.overlay
display.full_frame
display.refresh_sync
input.navigation
input.touch
video.h264_decode
video.h265_decode
radio.tune_5ghz
radio.signal_level
radio.spectrum_scan
radio.raw_iq
radio.analog_fm_demod
radio.antenna_select
radio.antenna_diversity
sensors.head_pose
telemetry.digital_link
dvr.control
```

Plugins declare required and optional capabilities. Missing required capabilities prevent activation. Missing optional capabilities produce graceful degradation.

### 6.3 Status semantics

Unsupported operations must never crash, throw an unhandled exception, or pretend to succeed. All bindings map to common statuses:

```rust
pub enum GogStatus {
    Ok,
    Unsupported,
    PermissionDenied,
    Busy,
    InvalidArgument,
    TemporarilyUnavailable,
    DeviceError,
}
```

`Unsupported` is an expected result and should not generate a frightening user error. Actual device failures remain distinguishable.

### 6.4 Plugin manifest example

```json
{
  "id": "org.opengoggles.spectrum",
  "version": "1.0.0",
  "api": "^1.0",
  "runtime": "lua",
  "entrypoint": "main.lua",
  "permissions": ["radio.receive", "display.overlay"],
  "requires": ["radio.tune_5ghz", "display.overlay"],
  "optional": ["radio.raw_iq", "radio.antenna_diversity"],
  "supported_modes": ["analog", "enhanced_digital"]
}
```

## 7. Performance and latency contract

FPV latency is a primary product requirement, not a later optimization.

### 7.1 DJI Digital fast path

When the runtime is installed but no relevant feature is active:

- Do not copy, convert, encode, decode, or queue stock DJI video frames.
- Do not route video through Lua, JavaScript, IPC, or a new compositor.
- Use a minimal no-op hook/branch or avoid the frame path entirely.
- Do not wait for plugins.
- Do not alter DJI radio scheduling.
- Preserve recording, OSD, pairing, and supported air-unit compatibility.

Target: **no statistically measurable increase in glass-to-glass DJI Digital latency** compared with fully stock firmware. Absolute zero nanoseconds cannot be guaranteed, but the difference must remain beneath practical repeatable measurement resolution.

### 7.2 Overlay path

- Plugins submit compact draw commands, not framebuffers.
- A native Rust renderer composites commands through the closest safe existing display hook.
- Overlay callbacks have bounded CPU time.
- A slow plugin causes its overlay update to be skipped; it never delays frame presentation.
- Initial target: less than 0.25 ms added CPU work per displayed frame on supported hardware, subject to measurement and revision.

### 7.3 Analog path

Preferred pipeline:

```text
RF samples -> native FM demodulation -> NTSC/PAL synchronization -> direct display
```

Avoid:

```text
RF -> analog frame -> H.264 encode -> DJI decoder -> queued frame -> display
```

Requirements:

- Receive-only by default and in normal public builds.
- Native Rust/C hot path with ARM NEON/SIMD where useful.
- Fixed/preallocated buffers after initialization.
- Lock-free or bounded transport between capture, DSP, and display.
- No unbounded queues.
- Drop stale samples/frames rather than increasing latency.
- Incremental/line-based decode and presentation where hardware permits.
- Panel-refresh synchronization/genlock research.
- No logging, allocation, scripting, or package work in real-time threads.
- Maintain a fast, verified restoration path to DJI Digital.

### 7.4 Scheduling classes

| Class | Examples | Policy |
|---|---|---|
| Radio real-time | IQ capture, demodulation, diversity | Dedicated high-priority bounded threads |
| Display real-time | present, refresh sync, native overlay render | Bounded work; never wait for plugins |
| Interactive | menus, Lua/JS callbacks | Time- and memory-budgeted |
| Background | logs, package checks, indexing | Lowest priority; suspend during pressure |

## 8. Plugin safety and sandboxing

Lua and JavaScript plugins receive:

- fixed memory budgets;
- instruction/execution-time budgets;
- event-driven scheduling;
- private storage;
- explicit permissions;
- curated modules only;
- no direct access to `/dev`, `/proc`, firmware partitions, raw sockets, or arbitrary system commands;
- no RF transmit API in the ordinary SDK.

Remove or restrict unsafe Lua libraries such as unrestricted `io`, `os`, `debug`, native module loading, and arbitrary `require`. QuickJS receives no Node.js compatibility promise, DOM, or unrestricted filesystem/network layer.

Native plugins run out-of-process where practical and are a separate trust tier. A native plugin failure must not take down the stock DJI process or prevent safe-mode boot.

## 9. Universal installer

Ship one Rust desktop application for Windows and Linux initially; macOS may follow. The installer provides one user-facing action but chooses an exact target plan internally.

### 9.1 Detection

Use multiple signals:

- USB VID/PID and interface layout;
- DJI model/product identity;
- E3T target identifier (`ZV300`, `ZV900`, `ZV901`, `ZV902`);
- exact external firmware version;
- internal build fingerprint where safely readable;
- hashes or signatures of any file that would be hooked/patched.

Never rely only on a shared USB VID/PID. Unknown combinations fail closed without changing the device.

### 9.2 Installation composition

Shared payload:

```text
runtime + plugin manager + SDK services + package verifier + common UI
```

Selected payload:

```text
model/firmware bootstrap
display backend
input backend
video backend
radio backend
symbol/offset manifest
health checks
rollback recipe
```

Example compatibility manifest:

```json
{
  "target": "zv901",
  "firmware": "01.10.0000",
  "build_fingerprint": "EXACT_VALUE_REQUIRED",
  "runtime_api": "1.0",
  "backend": "zv901-01.10",
  "preconditions": {},
  "operations": [],
  "health_checks": [],
  "rollback": []
}
```

### 9.3 Transactional install flow

1. Detect and positively identify target and firmware.
2. Display support status and planned actions.
3. Check battery, storage, USB stability, and conflicting DJI software.
4. Back up every modified file/partition plus metadata and hashes.
5. Install a temporary/nonpersistent bootstrap where possible.
6. Start runtime in validation mode with third-party plugins disabled.
7. Verify stock display, input, watchdog, and DJI Digital health.
8. Enable persistence only after validation.
9. Save and test rollback information.
10. Never continue after an unexpected hash, layout, or identity mismatch.

## 10. Boot safety, bypass, and recovery

Implement redundant recovery paths:

1. **Boot watchdog:** runtime must signal healthy; repeated failures automatically bypass it.
2. **Crash counter:** three failed starts disable third-party plugins and enter Safe Mode.
3. **Button/touch chord:** a model-specific held input requests Stock Bypass once input becomes available.
4. **USB recovery:** installer can disable/uninstall the runtime without relying on the goggles UI.
5. **Stock-only marker:** a recoverable configuration flag forces stock boot.
6. **Transactional mode switch:** failed analog/external-video activation automatically restores DJI Digital.
7. **Original binaries retained:** prefer memory hooks and separate files; never destroy the only stock copy.

Document that boot-button detection may not exist early enough to be the only recovery mechanism.

## 11. DJI integration and plugin opportunities

Potential Enhanced Digital plugins:

- original open themes resembling stock DJI;
- custom icons, colors, fonts, wallpapers, alert presentation, and menu layouts;
- additional link-quality, bitrate, latency, battery, GPS, home-direction, and temperature widgets;
- OSD customization and improved font/color support where the pipeline allows;
- DVR shortcuts and recording indicators;
- spectator streaming and USB/network video output;
- head-tracking output and configuration;
- race timers and AR gate overlays;
- warning filters that preserve required safety alerts;
- flight-profile shortcuts;
- accessibility and high-contrast themes;
- diagnostic overlays and radio spectrum tools.

Expose normalized, optional telemetry structures. Device backends translate unstable DJI structures into stable API objects. Plugins must not contain firmware offsets.

## 12. Repository layout

Recommended monorepo:

```text
/
├── README.md
├── LICENSES/
├── docs/
│   ├── architecture.md
│   ├── safety.md
│   ├── compatibility.md
│   ├── latency-methodology.md
│   └── reverse-engineering-notes/
├── api/
│   ├── schema/
│   ├── generated-rust/
│   ├── generated-c/
│   ├── generated-lua/
│   └── generated-typescript/
├── runtime/
│   ├── supervisor/
│   ├── plugin-host-lua/
│   ├── plugin-host-js/
│   ├── compositor/
│   └── capability-registry/
├── backends/
│   ├── common-e3t/
│   ├── zv300/
│   ├── zv900/
│   ├── zv901/
│   └── zv902/
├── radio/
│   ├── sparrow2/
│   ├── p1/
│   └── analog-dsp/
├── bootstraps/
│   ├── zv300/
│   ├── zv900/
│   ├── zv901/
│   └── zv902/
├── installer/
├── simulator/
├── plugins/
│   ├── first-party/
│   └── examples/
├── test/
│   ├── fixtures/
│   ├── hardware-in-loop/
│   └── latency-rig/
└── tools/
    ├── read-only-recon/
    ├── report-redactor/
    └── package-builder/
```

## 13. Development roadmap

### Phase 0 — Governance and read-only research

- Choose final name after collision/trademark search.
- Establish receive-only and personally owned hardware policy.
- Define contribution, responsible disclosure, and firmware-binary rules.
- Build read-only device reconnaissance for Windows/Linux.
- Generate redacted hardware/firmware reports.
- Create verified device/firmware capability matrix.
- Do not redistribute DJI firmware, keys, proprietary binaries, or personal flight data.

### Phase 1 — Portable core and simulator

- Define API schema, capability rules, statuses, permissions, and plugin manifest.
- Implement Rust runtime skeleton on desktop.
- Build simulated display/input/radio backends.
- Add Lua host and TypeScript definitions.
- Create sample stock-style menu, telemetry widget, and capability inspector plugins.
- Add deterministic tests ensuring unsupported calls degrade cleanly.

### Phase 2 — Integra-first hardware proof

- Begin with read-only ZV901 reconnaissance and exact firmware/build identification.
- Establish a personally owned Integra hardware test loop with redacted reports and repeatable fixtures.
- Research temporary execution, recovery, stock bypass, display hooks, telemetry, and radio capabilities in that order.
- Demonstrate stock behavior before adding any persistent runtime changes.
- Measure baseline behavior and document every result as Integra-specific.
- Keep G3/N3 knowledge as reference material only; do not claim cross-device support.

### Phase 3 — Integra analog research

- Wrap verified receive-only Sparrow2 functions behind generic radio capabilities.
- Add spectrum/RSSI diagnostic plugin.
- Add native NTSC analog pipeline, then PAL.
- Implement transactional DJI Digital <-> Analog switching without reboot.
- Optimize diversity, refresh synchronization, dropout handling, and direct presentation.
- Bench-test before any flight use.

### Phase 4 — Other hardware when available

- Validate public ZV900 bootstrap/root work on explicitly supported firmware.
- Implement ZV900 display/input/video backend.
- Port portable UI plugins without source changes.
- Characterize P1/radio capture safely.
- Implement generic analog capabilities only after validation.

### Phase 5 — Broader multi-device validation

- Target the user's latest Integra firmware, expected `01.10.0000`, but verify directly.
- Start with read-only USB/firmware mapping.
- Compare ZV901 and ZV900 services, files, partitions, symbols, and radio topology.
- Establish temporary code execution before persistence.
- Implement ZV901 stock bypass and recovery before plugins.
- Port common ZV900 family backend where proven; never assume offsets or radio behavior.
- Add analog only after receive-only sample access is demonstrated.

### Phase 6 — Ecosystem hardening

- Signed packages and reproducible builds.
- Public plugin SDK and simulator.
- Compatibility CI using firmware metadata without distributing proprietary images.
- Hardware-in-loop testing across devices and supported firmware.
- Plugin registry with automated permission/capability checks.
- Formal API stability and deprecation policy.

## 14. Acceptance tests

Minimum credible multi-device MVP:

1. Same plugin package runs on G3 and N3 without source changes.
2. Installer detects model and exact firmware and refuses an unknown combination.
3. Installed-but-inactive runtime produces no measurable DJI Digital latency regression.
4. Stock DJI pairing, video, OSD, recording, and supported-air-unit behavior remain functional.
5. Lua plugin adds a stock-style menu and overlay without accessing frame memory.
6. Unsupported API call returns `Unsupported` and the plugin continues normally.
7. Deliberately hung Lua/JS plugin cannot stall display or radio threads.
8. Plugin crash triggers isolation/restart without crashing the stock DJI UI.
9. Repeated startup failure enters Safe Mode automatically.
10. Boot bypass or USB recovery returns the goggles to stock behavior.
11. Analog activation failure rolls back to DJI Digital without reboot.
12. Successful Analog -> DJI Digital transition restores stock link operation.
13. Uninstall restores original files/hashes and removes persistence.

## 15. Latency validation methodology

Build a repeatable physical rig rather than relying on software timestamps alone:

- transmitter-controlled LED or synchronized visual transition;
- high-speed camera and/or photodiode at the goggles display;
- repeated randomized transitions to avoid refresh-phase bias;
- compare median, mean, p95, p99, and worst observed latency;
- record panel mode, refresh rate, recording state, firmware, radio mode, temperature, plugin set, and runtime build;
- test fully stock, installed/inactive, Enhanced Digital with overlay, Analog, and stressed plugin conditions.

Performance regressions block release. Do not accept average-only metrics that hide jitter or queued frames.

## 16. Security, legal, and licensing rules

- Research only personally owned hardware and receive-only RF functionality by default.
- Do not ship DJI firmware, proprietary libraries, signing keys, calibration secrets, or private logs.
- Prefer clean-room interfaces and documented open research.
- Treat Visor as proof of feasibility and product inspiration, not a code source unless its developers explicitly license or contribute code.
- Track every dependency and its license.
- OpenDJI is currently a promising MIT-licensed research foundation; verify the license of each copied component and revision.
- GPL analog implementations may require GPL distribution of derivative components. Keep license boundaries explicit and obtain legal review before public binary distribution.
- Do not expose arbitrary memory/register writes through the normal plugin SDK.
- Do not expose RF transmission in the ordinary API.
- Redact serial numbers and identifiers from diagnostic reports by default.
- Warn users that firmware updates can invalidate compatibility and must be tested before installation.

## 17. Known risks and unanswered questions

1. No validated latest-firmware ZV901 bootstrap/root path yet; this is the primary research problem for the initial release.
2. Exact P1/Integra radio sample capabilities remain unverified publicly.
3. Firmware updates may change symbols, offsets, SELinux policy, boot behavior, or USB protocols.
4. Stock UI hooks may differ even within one model across firmware versions.
5. Some OSD is produced upstream by an air unit/flight controller rather than the goggles; customization boundaries must be mapped.
6. Single-radio devices may not support simultaneous DJI Digital and analog receive.
7. Early button input may be unavailable for boot bypass, requiring watchdog and USB recovery.
8. Hardware validation is limited to Integra until additional goggles become available; simulator results must be labeled separately.
9. Native plugins cannot be fully sandboxed in-process.
10. QuickJS-NG Android ARM64 behavior needs device validation.
11. Overlay hooks may introduce small measurable work; performance must be tested, not assumed.
12. Closed-source installer ecosystems and device-locked plugins are incompatible with the project's open, auditable goals.

## 18. Open-source references and prior art

Use these as research inputs; verify current branches, licenses, supported firmware, and safety notes before reuse:

- OpenDJI — open G3/N3 root, mod-framework, display, and Sparrow2 research: https://github.com/LAP87/OpenDJI
- OpenG3 — open G3 persistent mod platform and desktop tooling: https://github.com/LeZed97/OpenG3
- OpenGoggles — G3 persistence/analog integration building on OpenDJI: https://github.com/morrob955/OpenGoggles
- AnalG3N — open G3/N3 analog platform: https://github.com/0x796935/AnalG3N
- OpenG2 — public Goggles 2 root research: https://github.com/unRealityWorks/OpenG2
- Goggles Bridge — stock USB video work for Goggles 2/Integra: https://github.com/Ammaar-Alam/goggles-bridge
- Shramko Goggles Link and analog research: https://github.com/AndriiShramko/shramko-goggles-link and https://github.com/AndriiShramko/shramko-analog-fpv-link
- HaloOS — G2 platform and Integra roadmap; treat as external/proprietary unless source licensing says otherwise: https://halo.racecopter.io/
- WTFOS — useful earlier-generation package/mod-loader precedent, not directly compatible with these targets: https://github.com/fpv-wtf/wtfos
- Lua: https://www.lua.org/
- QuickJS-NG: https://github.com/quickjs-ng/quickjs

## 19. Initial Codex implementation assignment

Start with Phase 0 and Phase 1 only. Do not modify goggles, attempt root, enable ADB, patch firmware, or write to any device in the first implementation.

Deliver:

1. Rust workspace matching the proposed monorepo at a practical starter scale.
2. `api/schema` containing versioned definitions for capabilities, statuses, permissions, lifecycle events, display commands, and a minimal receive-only radio interface.
3. Generated or hand-written initial Rust, C, Lua, and TypeScript bindings derived from the same schema; generation may be implemented incrementally.
4. Desktop simulator with mock G3, N3, G2, and Integra profiles.
5. Lua plugin host with memory/time limits and dangerous standard libraries disabled.
6. Example stock-style settings plugin and capability-inspector plugin.
7. Read-only Windows/Linux reconnaissance utility that:
   - enumerates USB devices;
   - recognizes likely DJI devices without sending write/control commands;
   - records model/firmware only when exposed safely;
   - redacts serials and stable personal identifiers;
   - emits a JSON report suitable for adding fixtures;
   - clearly marks unknown or inferred values.
8. Installer UI skeleton that performs detection and compatibility lookup but has no mutation capability.
9. Automated tests for capability negotiation, `Unsupported` behavior, plugin timeout, manifest validation, and unknown-device refusal.
10. Architecture, threat-model, safety, contribution, and latency-methodology documentation.

Engineering constraints for the first assignment:

- Stable Rust unless a documented requirement forces nightly.
- Deny unsafe Rust by default; isolate and document required `unsafe` blocks.
- No network dependency at runtime for basic operation.
- Reproducible dependency lockfile.
- No DJI binaries, keys, firmware images, or copied proprietary assets.
- Read-only device tooling only.
- Treat all firmware/device facts as data in manifests, not scattered conditionals.
- All unsupported functions return a typed result rather than panic.
- No Lua/JS execution on real-time threads.
- Tests and simulator must run without goggles attached.

Definition of done for the first assignment:

```text
cargo test --workspace
```

passes; the simulator loads the same Lua plugin against all four mock device profiles; missing features degrade through `Unsupported`; the reconnaissance tool produces a redacted JSON fixture; and no component contains device-write functionality.

## 20. Product statement

The project succeeds if owners experience one cohesive, stock-like goggles environment while DJI Digital remains reliable and low latency. Hardware differences are absorbed by audited backends; plugins target capabilities instead of models; analog and future video systems become selectable modes; and every modification remains measurable, reversible, and recoverable.

