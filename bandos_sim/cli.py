"""Developer CLI for running the BandOS simulator locally."""

import argparse
import json

from .control import serve
from .core import Simulator
from .fixtures import load_fixture


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Run the BandOS developer simulator")
    parser.add_argument("--dump", action="store_true", help="print state as JSON and exit")
    parser.add_argument("--no-browser", action="store_true", help="serve without opening a browser")
    parser.add_argument("--port", type=int, default=0, help="local port (default: choose an available port)")
    parser.add_argument("--fixture", help="load a JSON simulator fixture")
    args = parser.parse_args(argv)
    simulator = Simulator(load_fixture(args.fixture) if args.fixture else None)
    if args.dump:
        print(json.dumps({
            "state": simulator.state_dict(),
            "capabilities": simulator.capabilities(),
            "plugins": simulator.loaded_plugins(),
        }, indent=2, sort_keys=True))
    else:
        serve(simulator, port=args.port, open_browser=not args.no_browser)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
