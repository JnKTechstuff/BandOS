"""Machine-readable simulator contract metadata."""

SCHEMA_VERSION = "1"


def api_schema() -> dict:
    return {
        "schema_version": SCHEMA_VERSION,
        "transport": "localhost-json",
        "default_bind": "127.0.0.1",
        "read_endpoints": ["/state", "/capabilities", "/plugins", "/events", "/snapshot", "/schema", "/menu", "/ui"],
        "commands": {
            "reset": {"args": {}},
            "advance": {"args": {"milliseconds": "integer 0..86400000"}},
            "emit_event": {"args": {"event_type": "string", "payload": "object"}},
            "navigate": {"args": {"item_id": "string"}},
            "back": {"args": {}},
            "simulate": {"args": {"field": "allowlisted state field", "value": "validated scalar"}},
        },
        "security": {
            "loopback_by_default": True,
            "arbitrary_shell": False,
            "arbitrary_filesystem": False,
            "usb_access": False,
        },
    }
