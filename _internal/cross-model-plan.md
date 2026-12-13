# Cross-model implementation plan

## Shared layer

- identity parsing;
- capability discovery;
- event and telemetry schema;
- simulator controls;
- plugin APIs;
- safety and refusal behavior;
- logging and evidence format.

## Model-specific layers

| Model | Code | Current role | Backend family | Hardware status |
|---|---|---|---|---|
| Goggles 2 | ZV900 | comparison reference | stock Virtual Flight bridge | not available |
| Integra | ZV901 | primary target | stock Virtual Flight bridge first | awaiting hardware |
| Goggles 3 | ZV902 | research reference | receiver/service/radio research | not available |
| N3 | ZV300 | research reference | diagnostic/SDR research | not available |

## Development order

1. Keep simulator and schemas model-neutral.
2. Use ZV902 and ZV300 public research to refine adapter boundaries.
3. Validate ZV901 identity and stock USB behavior on the real Integra.
4. Implement the first physical adapter as read-only.
5. Compare observed ZV901 behavior with ZV900, ZV902, and ZV300 only after evidence is collected.
6. Add model-specific capabilities behind explicit firmware and identity gates.

## Rule

Shared UI concepts may influence simulator design, but firmware, radio, root, display, and recovery code must remain model-specific until directly demonstrated otherwise.