# Integra first-session plan

## Goal

Establish a trustworthy baseline for the user's actual ZV901 unit before any root or analog investigation.

## Session outputs

- sanitized USB inventory;
- identity and firmware record;
- state-transition table;
- recovery result;
- decision on whether a safe diagnostic surface exists;
- list of unknowns that remain.

## State table

| State | VID:PID | Interfaces | Identity | Read-only result | Recovery |
|---|---|---|---|---|---|
| Cold boot | pending | pending | pending | pending | pending |
| Normal menu | pending | pending | pending | pending | pending |
| DJI Virtual Flight | pending | pending | pending | pending | pending |
| After normal disconnect | pending | pending | pending | pending | pending |

## Decision gates

- Gate A: If identity is not ZV901, stop and do not use Integra assumptions.
- Gate B: If descriptors match the public stock path, implement the read-only transport adapter.
- Gate C: If a diagnostic interface appears naturally, document it before interacting further.
- Gate D: If no diagnostic surface appears, continue with firmware and hardware research; do not force one.
- Gate E: Root research begins only after a recovery plan exists and the user explicitly authorizes device-changing work.
- Gate F: Analog research begins with an external receive-only source and the known stock display path, independent of root.

## No-device work completed

- public ZV901 identity and USB map documented;
- stock Virtual Flight display path documented;
- Goggles 2 and Goggles 3 root methods mapped as comparative references;
- read-only parser and simulator added;
- frame-size safety guard added;
- hardware evidence and stop-condition checklist added.