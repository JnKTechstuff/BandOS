# BandOS coding practices

These practices apply to core code, simulator code, plugins, tests, and future hardware adapters.

## Readability

- Prefer small modules with one clear responsibility.
- Use descriptive names instead of clever abbreviations.
- Keep public interfaces stable and document them near their definitions.
- Keep functions short enough that their inputs, side effects, and return values are obvious.
- Prefer standard-library solutions in the core when they preserve portability.
- Keep platform-specific code behind explicit adapters.

## Comments

- Comment why a decision exists, not what an obvious line does.
- Add comments for protocol quirks, safety limits, compatibility traps, and non-obvious invariants.
- Do not comment every line or restate the code in prose.
- When a behavior comes from external research, link the source in the relevant internal note or module documentation.
- Mark assumptions and unverified hardware behavior explicitly.
- Remove stale comments when behavior changes.

## AI-agent discoverability

- Put a concise module docstring at the top of non-trivial modules.
- Give public classes and functions clear docstrings when their contract is not self-evident.
- Use typed inputs and outputs for public interfaces.
- Keep event names, capability names, and error meanings stable and documented.
- Prefer structured JSON and deterministic fixtures over human-only console output.
- Add a focused test for each new public behavior.
- Keep safety boundaries visible in code and documentation.

## Testing

- Every simulator scenario should be reproducible from a reset state.
- Test both successful and refusal paths.
- Test unknown model identities and malformed input.
- Keep hardware-free tests runnable on all supported desktop operating systems.
- Never make a unit test depend on a connected DJI device.
- Hardware tests must be explicitly labeled and separated from simulator tests.

## Safety and review

- No device-changing behavior in a read-only adapter.
- No arbitrary shell, filesystem, network, or USB access through the AI control surface.
- Any new capability must state its authority, side effects, and failure behavior.
- Preserve third-party notices and license boundaries.
- Prefer a clear refusal over silently guessing a model, firmware, or protocol.