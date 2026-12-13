# Integra hardware readiness checklist

This is the first-session plan for when the physical DJI Goggles Integra is available. It is intentionally read-only.

## Before connecting

- Record the unit serial number privately; do not publish it.
- Record visible firmware/software versions.
- Confirm a known-good USB data cable and direct computer port.
- Prepare a recovery log and screen recording if desired.
- Ensure no other DJI goggles are connected.
- Start with the goggles fully charged or externally powered.

## Capture in order

1. Cold-boot state: USB descriptors, VID/PID, interfaces, endpoints, and bus name.
2. Normal menu: repeat the same inventory.
3. DJI Virtual Flight: repeat the same inventory.
4. Read the identity reply and confirm E3T ZV901.
5. Record whether any interface or PID appears/disappears between states.
6. Record only version/status replies that are already documented as read-only.
7. Disconnect normally and confirm the goggles recover without a power cycle.

## Stop conditions

Stop immediately and preserve logs if:

- the model identity is not ZV901;
- a command would write storage, change USB composition, restart a service, reboot, or enter a bootloader;
- a tool requests a firmware image, key, exploit payload, or undocumented binary;
- the goggles stop responding;
- the next action cannot be reversed or its recovery path is unknown.

## Evidence to save

- timestamp in UTC;
- host OS and USB library version;
- device VID/PID and descriptors;
- interface and endpoint list;
- raw identity reply with serials redacted;
- visible firmware version;
- menu/state used for each observation;
- exact command name and whether it was read-only;
- result, error, and recovery behavior.

## First hardware-dependent questions

- Does ZV901 expose only stock 2ca3:0020 or another diagnostic composition?
- Does the public 28/1 identity exchange behave as expected?
- Are any ADB, fastboot, recovery, or radio-die interfaces visible without changing state?
- Does the Virtual Flight display path work on this unit and firmware?
- Can the device be disconnected and reconnected safely after each observation?