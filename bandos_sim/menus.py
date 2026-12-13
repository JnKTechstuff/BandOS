"""Portable menu tree for simulated goggles and future device frontends."""

from dataclasses import dataclass
from typing import Any


@dataclass(frozen=True)
class MenuItem:
    item_id: str
    label: str
    kind: str = "page"
    capability: str | None = None
    parent: str = "home"
    owner: str = "bandos"


class MenuController:
    def __init__(self, simulator: Any) -> None:
        self.simulator = simulator
        self._items: dict[str, MenuItem] = {
            item.item_id: item for item in (
                MenuItem("home", "BandOS", parent=""),
                MenuItem("device", "Device"),
                MenuItem("display", "Display", capability="display.bridge|display.receiver"),
                MenuItem("radio", "Radio", capability="radio.research"),
                MenuItem("telemetry", "Telemetry", capability="telemetry.read"),
                MenuItem("plugins", "Plugins"),
            )
        }
        self._path = ["home"]

    def reset(self) -> None:
        self._path = ["home"]

    def add(self, item: MenuItem) -> None:
        if item.item_id in self._items or item.parent not in self._items:
            raise ValueError("duplicate menu ID or unknown parent")
        if item.kind != "page":
            raise ValueError("only navigation pages are supported")
        self._items[item.item_id] = item

    def remove_owner(self, owner: str) -> None:
        if owner == "bandos":
            raise ValueError("cannot remove core menus")
        removed = {key for key, item in self._items.items() if item.owner == owner}
        if any(item.parent in removed and item.item_id not in removed for item in self._items.values()):
            raise ValueError("menu owner has foreign children")
        for key in removed:
            del self._items[key]
        if any(key in removed for key in self._path):
            self.reset()

    def _available(self, item: MenuItem) -> bool:
        return item.capability is None or any(
            capability in self.simulator.capabilities()
            for capability in item.capability.split("|")
        )

    def view(self) -> dict[str, Any]:
        current = self._items[self._path[-1]]
        children = [item for item in self._items.values()
                    if item.parent == current.item_id and self._available(item)]
        state = self.simulator.state_dict()
        detail = state.get(current.item_id, {})
        return {
            "path": list(self._path),
            "title": current.label,
            "items": [{"id": item.item_id, "label": item.label, "kind": item.kind}
                      for item in children],
            "detail": detail,
        }

    def navigate(self, item_id: str) -> dict[str, Any]:
        current = self._path[-1]
        item = self._items.get(item_id)
        if item is None or item.parent != current or not self._available(item):
            raise ValueError("menu item is unavailable from this page")
        self._path.append(item_id)
        self.simulator.emit_event("menu.navigated", {"item_id": item_id})
        return self.view()

    def back(self) -> dict[str, Any]:
        if len(self._path) > 1:
            self._path.pop()
            self.simulator.emit_event("menu.back", {"item_id": self._path[-1]})
        return self.view()
