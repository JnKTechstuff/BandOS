# Developer tooling and release preparation

## Current recommendation

Keep the simulator core as a standard-library Python package and make the localhost JSON contract the language-neutral integration point. This gives Python, Rust, JavaScript/TypeScript, Lua, and other tooling a common surface without forcing one plugin language.

## CLI first

The CLI is the most portable developer surface and the easiest one for CI and AI agents to drive. It should remain complete even if the optional GUI is not installed.

## Optional desktop GUI

Once the simulator API and event schema stabilize, add a thin desktop GUI rather than duplicating simulator logic. A GUI should call the same local API as agents and tests.

Potential implementation choices:

- Tauri: small cross-platform shell with a web UI and a native sidecar;
- Qt/PySide: mature desktop widgets and broad OS support, at the cost of a larger runtime;
- browser UI: simplest development path when the local API is running, with no installer needed.

Do not make the GUI a prerequisite for plugin development.

## Packaging

Near-term:

- publish the Python package and CLI through a normal build pipeline;
- provide source distribution and platform-specific standalone bundles later;
- keep optional dependencies out of the core;
- publish checksums and a software bill of materials for releases;
- test Windows, macOS, and Linux in CI.

## Plugin distribution

Start with local plugins and explicit manifests. Later, add a registry format containing:

- plugin ID and semantic version;
- simulator API version;
- supported capabilities;
- license and attribution;
- supported platforms;
- declared permissions;
- test status.

Never load executable plugin code merely because it appears in a remote registry. Installation must be explicit and permission-aware.

## AI-agent workflow

AI agents should use the same public simulator contract:

1. inspect capabilities;
2. create a snapshot;
3. run a named scenario;
4. read structured events and state;
5. run tests;
6. reset and report.

Agent adapters should be constrained to simulator commands and should not receive arbitrary host permissions.