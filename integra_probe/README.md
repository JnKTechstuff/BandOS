# Integra preparation package

This package is intentionally hardware-independent.

## Current capabilities

- parse captured identity replies;
- recognize the public Integra model code ZV901;
- enforce the conservative encoded-frame size guard;
- simulate the stock Virtual Flight session flow;
- provide a CLI for offline identity evidence.

## Explicit non-capabilities

- no USB access;
- no ADB or fastboot access;
- no firmware handling;
- no root or exploit logic;
- no radio transmission;
- no device writes or reboot commands.

Run the tests with:

    python -m unittest discover -s tests

Parse a captured identity reply with:

    bandos-integra-parse "E3T ZV901 AC simulated"
