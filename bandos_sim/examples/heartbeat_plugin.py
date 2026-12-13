"""Example plugin that demonstrates lifecycle and event hooks."""

from bandos_sim.plugin_api import PluginContext, PluginManifest


class HeartbeatPlugin:
    manifest = PluginManifest(
        plugin_id="example.heartbeat",
        name="Heartbeat example",
        version="0.1.0",
        capabilities=("example.events",),
    )

    def on_load(self, context: PluginContext) -> None:
        context.emit("plugin.loaded", {"plugin_id": self.manifest.plugin_id})

    def on_event(self, context: PluginContext, event: dict) -> None:
        if event["event_type"] == "clock.advanced":
            context.emit("heartbeat", {"at_ms": event["timestamp_ms"]})

    def on_unload(self, context: PluginContext) -> None:
        context.emit("plugin.unloaded", {"plugin_id": self.manifest.plugin_id})


def create_plugin() -> HeartbeatPlugin:
    return HeartbeatPlugin()
