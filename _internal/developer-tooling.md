# Developer tooling and release preparation

## Current architecture

The shipped BandOS app is Rust (`app/`). It owns desktop navigation, host-side
USB discovery, local settings, the GitHub plugin catalog, and the everyday
simulator. Rhai scripts provide the first bundled plugin path without a Python
runtime. The earlier Python simulator remains a research reference.

## Developer access

Keep machine-readable simulator state and deterministic event flows available
to local automation as the Rust app matures. Do not expose arbitrary device,
shell, or filesystem control through that surface.

## Desktop experience

Use the approved BandOS logo and a restrained workshop aesthetic: clear device
state, useful actions, and no false success state for unverified hardware.
Keep the end-user app a single downloadable package per operating system.

## Packaging

Build and test the Rust app on Windows, macOS, and Linux. Keep bundled assets
and dependency versions pinned through Cargo.lock. Publish checksums alongside
release packages when the packaging workflow is ready.

## Plugin distribution

The GitHub catalog searches for the `bandos-plugin` topic and reads a root
`bandos-plugin.json`. The manifest includes:

- name and semantic version;
- entrypoint path;
- simulator model codes and capabilities;
- optional GitHub rating issue.

Never load executable plugin code merely because it appears in search results.
Installation is an explicit user action. Treat ratings as community signals,
not trust or compatibility verification.

## AI-agent workflow

AI agents should use the same public simulator contract:

1. inspect capabilities;
2. create a snapshot;
3. run a named scenario;
4. read structured events and state;
5. run tests;
6. reset and report.

Agent adapters should be constrained to simulator commands and should not receive arbitrary host permissions.
