# BandOS simulator roadmap

## Implemented preparation

- deterministic simulator state;
- simulated ZV901 device fixture;
- versioned plugin manifest and lifecycle API;
- capability discovery;
- event log with sequence numbers and simulated timestamps;
- snapshot and reset;
- localhost JSON control service bound to loopback;
- explicit command allowlist;
- example plugin;
- unit-test coverage;
- CI workflow for hardware-free tests.

## Next no-hardware increments

- schema versioning for state and events;
- fixture files in JSON so contributors can add scenarios without Python;
- plugin discovery from an explicit directory or entry-point metadata;
- compatibility test matrix for Python versions and operating systems;
- optional WebSocket event streaming behind an explicit opt-in;
- structured test reports for agent consumption;
- a small cross-platform desktop shell after the API stabilizes.

## Compatibility principles

- standard library first for the core;
- JSON over localhost for broad language support;
- no mandatory vendor SDK;
- no mandatory cloud service;
- no hardware requirement for plugin development;
- capability discovery instead of model-specific assumptions;
- versioned event and state schemas;
- graceful degradation when optional features are unavailable.

## Security boundaries

- loopback-only by default;
- no arbitrary command execution;
- no arbitrary file reads or writes;
- no USB access from the simulator service;
- no device-modification commands;
- every future privileged integration must be a separate, opt-in adapter.

## Hardware handoff

When the physical Integra is available, the first adapter should implement the simulator's same state/event contract over a read-only transport. Plugins should not need to know whether the source is simulated or physical.