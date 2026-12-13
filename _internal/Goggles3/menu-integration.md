# Goggles 3 menu integration boundary

The simulator's `MenuController` renders BandOS pages as JSON. Its browser UI is
a developer preview, not a copy of DJI's on-device interface. A future Goggles 3
frontend can render the same tree after its display and input routes are
validated on a supported firmware build.

## Current reference profile

- Identity: `E3T ZV902`.
- Display page: visible through `display.receiver`.
- Radio page: visible through `radio.research`; it reports simulated state only.
- Device, telemetry, and plugin pages: shared with other profiles.
- Actions: navigation and back. Radio tuning, root, installation, and firmware
  mutation are not simulator menu actions.

## Hardware adapter contract to investigate

1. Confirm exact model and firmware before loading a device frontend.
2. Map physical buttons and back navigation to `navigate` and `back`.
3. Identify a display surface for the BandOS tree without assuming DJI UI
   internals are identical across models.
4. Report capabilities from tested behavior, not the reference profile alone.
5. Keep the plugin menu API unchanged when the frontend changes.

Public architecture references are indexed in [sources.md](sources.md). This
file describes BandOS code and does not include vendor firmware or UI assets.
