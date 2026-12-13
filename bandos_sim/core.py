"""Deterministic BandOS simulator core with snapshots and plugin lifecycle."""

from copy import deepcopy
from dataclasses import asdict, dataclass
from typing import Any

from .plugin_api import Event, Plugin, PluginContext
from .menus import MenuController
from .model_profiles import profile_for_code


@dataclass(frozen=True)
class SimulatorSnapshot:
    now_ms: int
    state: dict[str, Any]
    event_count: int


class Simulator:
    def __init__(self, fixture: dict[str, Any] | None = None) -> None:
        self._initial_state = deepcopy(fixture or self.default_fixture())
        self._state = deepcopy(self._initial_state)
        self._now_ms = 0
        self._sequence = 0
        self._events: list[Event] = []
        self._plugins: dict[str, tuple[Plugin, PluginContext]] = {}
        self.menus = MenuController(self)

    @staticmethod
    def default_fixture() -> dict[str, Any]:
        return {
            "device": {
                "model_code": "ZV901",
                "identity": "E3T ZV901 SIMULATOR",
                "firmware": "simulated",
                "connected": True,
                "virtual_flight": False,
            },
            "radio": {
                "mode": "digital",
                "band": "5.8GHz",
                "channel": 1,
                "signal": -48,
            },
            "display": {
                "width": 1920,
                "height": 1080,
                "refresh_hz": 60,
                "last_frame_bytes": 0,
            },
            "telemetry": {
                "battery_percent": 100,
                "temperature_c": 24.0,
            },
        }

    def state_dict(self) -> dict[str, Any]:
        return deepcopy(self._state)

    def capabilities(self) -> list[str]:
        common = [
            "device.identity.read",
            "device.connection.simulate",
            "display.frame.simulate",
            "radio.state.simulate",
            "telemetry.read",
            "clock.advance",
            "events.read",
            "schema.read",
            "snapshot.create",
            "simulator.reset",
            "menu.read",
            "menu.navigate",
        ]
        profile = profile_for_code(str(self._state.get("device", {}).get("model_code", "")))
        return sorted(set(common) | set(profile.known_capabilities if profile else ()))

    def snapshot(self) -> SimulatorSnapshot:
        return SimulatorSnapshot(self._now_ms, self.state_dict(), len(self._events))

    def reset(self) -> None:
        self._state = deepcopy(self._initial_state)
        self._now_ms = 0
        self._sequence = 0
        self._events.clear()
        self.menus.reset()
        for plugin, context in self._plugins.values():
            self.menus.remove_owner(context.plugin_id)
            plugin.on_load(context)

    def advance(self, milliseconds: int) -> int:
        if milliseconds < 0 or milliseconds > 86_400_000:
            raise ValueError("advance must be between 0 and one simulated day")
        self._now_ms += milliseconds
        self.emit_event("clock.advanced", {"milliseconds": milliseconds})
        return self._now_ms

    def simulate(self, field: str, value: Any) -> dict[str, Any]:
        """Apply one validated synthetic input and emit its state change."""
        fields = {
            "device.connected": (bool, None, None),
            "device.virtual_flight": (bool, None, None),
            "telemetry.battery_percent": (int, 0, 100),
            "telemetry.temperature_c": ((int, float), -40, 125),
            "radio.signal": (int, -120, 0),
            "radio.channel": (int, 1, 99),
            "display.last_frame_bytes": (int, 0, 56_000),
        }
        if field not in fields:
            raise ValueError("synthetic field is not allowed")
        expected, minimum, maximum = fields[field]
        if not isinstance(value, expected) or isinstance(value, bool) and expected is not bool:
            raise ValueError("invalid synthetic value type")
        if minimum is not None and not minimum <= value <= maximum:
            raise ValueError("synthetic value is out of range")
        group, name = field.split(".")
        if group not in self._state:
            raise ValueError("fixture does not provide this state group")
        if field == "device.virtual_flight" and value and not self._state["device"].get("connected"):
            raise ValueError("cannot enter Virtual Flight while disconnected")
        self._state[group][name] = value
        if field == "device.connected" and not value:
            self._state["device"]["virtual_flight"] = False
        self.emit_event("state.changed", {"field": field, "value": value})
        return self.state_dict()

    def emit_event(self, event_type: str, payload: dict[str, Any], source: str = "simulator") -> None:
        self._sequence += 1
        event = Event(self._sequence, self._now_ms, event_type, deepcopy(payload), source)
        self._events.append(event)
        for plugin, context in list(self._plugins.values()):
            plugin.on_event(context, event.as_dict())

    def events(self, after: int = 0) -> list[dict[str, Any]]:
        return [event.as_dict() for event in self._events if event.sequence > after]

    def register(self, plugin: Plugin) -> None:
        plugin_id = plugin.manifest.plugin_id
        if plugin_id in self._plugins:
            raise ValueError(f"plugin already registered: {plugin_id}")
        context = PluginContext(self, plugin_id)
        self._plugins[plugin_id] = (plugin, context)
        try:
            plugin.on_load(context)
        except Exception:
            self.menus.remove_owner(plugin_id)
            del self._plugins[plugin_id]
            raise

    def unregister(self, plugin_id: str) -> None:
        plugin, context = self._plugins.pop(plugin_id)
        plugin.on_unload(context)
        self.menus.remove_owner(plugin_id)

    def loaded_plugins(self) -> list[dict[str, Any]]:
        return [asdict(plugin.manifest) for plugin, _ in self._plugins.values()]
