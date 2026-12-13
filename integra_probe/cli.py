"""Command-line entry point for offline/read-only Integra evidence parsing."""

import argparse
import json
import sys

from .protocol import parse_identity


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Parse a captured Integra identity reply")
    parser.add_argument("identity", nargs="?", help="captured identity text; stdin when omitted")
    args = parser.parse_args(argv)
    raw = args.identity if args.identity is not None else sys.stdin.read()
    identity = parse_identity(raw)
    print(json.dumps({
        "raw": identity.raw,
        "model_code": identity.model_code,
        "firmware_hint": identity.firmware_hint,
        "is_integra": identity.is_integra,
    }, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
