"""Developer CLI for running the BandOS simulator locally."""

import argparse
import json

from .control import serve
from .core import Simulator
from .fixtures import load_fixture


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Run the BandOS developer simulator")
    parser.add_argument("--serve", action="store_true", help="serve the localhost control API")
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--port", type=int, default=8765)
    parser.add_argument("--fixture", help="load a JSON simulator fixture")
    args = parser.parse_args(argv)
    simulator = Simulator(load_fixture(args.fixture) if args.fixture else None)
    if args.serve:
        serve(simulator, args.host, args.port)
    else:
        print(json.dumps({
            "state": simulator.state_dict(),
            "capabilities": simulator.capabilities(),
            "plugins": simulator.loaded_plugins(),
        }, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
