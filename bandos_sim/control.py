"""Small localhost JSON control surface for agents and test runners."""

import json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any

from .core import Simulator

ALLOWED_COMMANDS = {
    "state",
    "capabilities",
    "plugins",
    "events",
    "snapshot",
    "reset",
    "advance",
    "emit_event",
    "schema",
    "menu",
    "navigate",
    "back",
    "simulate",
}


class SimulatorService:
    def __init__(self, simulator: Simulator) -> None:
        self.simulator = simulator

    def execute(self, command: str, args: dict[str, Any] | None = None) -> dict[str, Any]:
        args = args or {}
        if command not in ALLOWED_COMMANDS:
            raise ValueError("command is not allowed")
        if command == "schema":
            from .schema import api_schema
            return api_schema()
        if command == "menu":
            return self.simulator.menus.view()
        if command == "navigate":
            return self.simulator.menus.navigate(str(args["item_id"]))
        if command == "back":
            return self.simulator.menus.back()
        if command == "simulate":
            return {"state": self.simulator.simulate(str(args["field"]), args["value"])}
        if command == "state":
            return {"state": self.simulator.state_dict()}
        if command == "capabilities":
            return {"capabilities": self.simulator.capabilities()}
        if command == "plugins":
            return {"plugins": self.simulator.loaded_plugins()}
        if command == "events":
            return {"events": self.simulator.events(int(args.get("after", 0)))}
        if command == "snapshot":
            snapshot = self.simulator.snapshot()
            return {"now_ms": snapshot.now_ms, "state": snapshot.state, "event_count": snapshot.event_count}
        if command == "reset":
            self.simulator.reset()
            return {"ok": True}
        if command == "advance":
            return {"now_ms": self.simulator.advance(int(args.get("milliseconds", 0)))}
        if command == "emit_event":
            event_type = str(args["event_type"])
            payload = args.get("payload", {})
            if not isinstance(payload, dict):
                raise ValueError("payload must be an object")
            self.simulator.emit_event(event_type, payload, source="control")
            return {"ok": True}
        raise AssertionError(command)


def make_handler(service: SimulatorService):
    class Handler(BaseHTTPRequestHandler):
        def _reply(self, status: int, body: dict[str, Any]) -> None:
            data = json.dumps(body, sort_keys=True).encode("utf-8")
            self.send_response(status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def do_GET(self) -> None:
            if self.path == "/ui":
                from .web_ui import PAGE
                data = PAGE.encode("utf-8")
                self.send_response(200)
                self.send_header("Content-Type", "text/html; charset=utf-8")
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                self.wfile.write(data)
                return
            command = self.path.strip("/") or "state"
            try:
                self._reply(200, service.execute(command))
            except (KeyError, TypeError, ValueError) as exc:
                self._reply(400, {"error": str(exc)})

        def do_POST(self) -> None:
            try:
                length = int(self.headers.get("Content-Length", "0"))
                body = json.loads(self.rfile.read(length) or b"{}")
                command = body["command"]
                result = service.execute(command, body.get("args"))
                self._reply(200, result)
            except (KeyError, TypeError, ValueError, json.JSONDecodeError) as exc:
                self._reply(400, {"error": str(exc)})

        def log_message(self, format: str, *args: Any) -> None:
            return

    return Handler


def serve(simulator: Simulator, host: str = "127.0.0.1", port: int = 8765) -> None:
    server = ThreadingHTTPServer((host, port), make_handler(SimulatorService(simulator)))
    try:
        server.serve_forever()
    finally:
        server.server_close()
