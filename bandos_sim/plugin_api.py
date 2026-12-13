"""Versioned plugin API for the BandOS developer simulator."""

from dataclasses import dataclass, field
from typing import Any, Protocol

PLUGIN_API_VERSION = "1"


@dataclass(frozen=True)
class PluginManifest:
    plugin_id: str
    name: str
    version: str
    api_version: str = PLUGIN_API_VERSION
    capabilities: tuple[str, ...] = ()


@dataclass
class PluginContext:
    simulator: Any
    plugin_id: str

    def emit(self, event_type: str, payload: dict[str, Any] | None = None) -> None:
        self.simulator.emit_event(event_type, payload or {}, source=self.plugin_id)

    def read_state(self) -> dict[str, Any]:
        return self.simulator.state_dict()

    def add_menu_page(self, item_id: str, label: str, parent: str = "plugins",
                      capability: str | None = None) -> None:
        from .menus import MenuItem
        self.simulator.menus.add(MenuItem(item_id, label, capability=capability,
                                          parent=parent, owner=self.plugin_id))


class Plugin(Protocol):
    manifest: PluginManifest

    def on_load(self, context: PluginContext) -> None:
        ...

    def on_event(self, context: PluginContext, event: dict[str, Any]) -> None:
        ...

    def on_unload(self, context: PluginContext) -> None:
        ...


@dataclass
class Event:
    sequence: int
    timestamp_ms: int
    event_type: str
    payload: dict[str, Any] = field(default_factory=dict)
    source: str = "simulator"

    def as_dict(self) -> dict[str, Any]:
        return {
            "sequence": self.sequence,
            "timestamp_ms": self.timestamp_ms,
            "event_type": self.event_type,
            "payload": self.payload,
            "source": self.source,
        }
