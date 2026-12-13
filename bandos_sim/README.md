# BandOS developer simulator

The simulator is the primary no-hardware development environment for BandOS plugins and integrations.

## Goals

- fast local iteration on Windows, macOS, and Linux;
- deterministic state and simulated time;
- plugin API with explicit manifests and capabilities;
- event injection and structured event logs;
- snapshots and reset for repeatable tests;
- localhost control for CI and AI-assisted development;
- no physical goggles required.

## Run locally

Print the default simulated state:

    python -m bandos_sim.cli

Start the localhost control service:

    python -m bandos_sim.cli --serve --port 8765

The service binds to 127.0.0.1 by default. It exposes only the documented simulator commands. It does not execute shell commands, open arbitrary files, access USB, or control the host.

## Control contract

GET endpoints:

- /state
- /capabilities
- /plugins
- /events
- /snapshot

POST body:

    {"command": "advance", "args": {"milliseconds": 100}}

Supported commands are state, capabilities, plugins, events, snapshot, reset, advance, and emit_event.

## Plugin contract

A plugin provides a manifest and lifecycle hooks:

- on_load(context)
- on_event(context, event)
- on_unload(context)

Plugins should use capability checks, keep side effects inside the simulator, and remain deterministic when possible. See examples/heartbeat_plugin.py.

## AI-agent integration

AI agents and coding tools can use the same localhost JSON contract as CI. The recommended loop is:

1. query capabilities;
2. query state and snapshot;
3. inject a named event or advance simulated time;
4. read the resulting event stream;
5. run the project's tests;
6. reset before the next scenario.

Agent integrations should never receive arbitrary shell, filesystem, network, or USB permissions through the simulator.