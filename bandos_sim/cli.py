"""Developer CLI for running the BandOS simulator locally."""

import argparse
import importlib.util
import json
from pathlib import Path

from .control import serve
from .core import Simulator
from .fixtures import load_fixture


def load_plugin(path: str):
    """Load an explicitly selected local plugin module with a create_plugin factory."""
    file_path = Path(path).expanduser().resolve()
    if not file_path.is_file() or file_path.suffix != ".py":
        raise ValueError(f"plugin must be a Python file: {path}")
    spec = importlib.util.spec_from_file_location(f"bandos_user_plugin_{file_path.stem}", file_path)
    if spec is None or spec.loader is None:
        raise ValueError(f"cannot load plugin: {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    factory = getattr(module, "create_plugin", None)
    if not callable(factory):
        raise ValueError(f"plugin must define create_plugin(): {path}")
    return factory()


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Run the BandOS developer simulator")
    parser.add_argument("--dump", action="store_true", help="print state as JSON and exit")
    parser.add_argument("--no-browser", action="store_true", help="serve without opening a browser")
    parser.add_argument("--port", type=int, default=0, help="local port (default: choose an available port)")
    parser.add_argument("--fixture", help="load a JSON simulator fixture")
    parser.add_argument("--plugin", action="append", default=[], metavar="FILE",
                        help="load a local Python plugin (repeatable)")
    args = parser.parse_args(argv)
    simulator = Simulator(load_fixture(args.fixture) if args.fixture else None)
    for path in args.plugin:
        simulator.register(load_plugin(path))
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
