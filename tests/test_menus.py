import unittest
from pathlib import Path

from bandos_sim.control import SimulatorService
from bandos_sim.core import Simulator
from bandos_sim.plugin_api import PluginManifest
from bandos_sim.fixtures import load_fixture


class MenuPlugin:
    manifest = PluginManifest("test.menu", "Menu test", "1.0")

    def on_load(self, context):
        context.add_menu_page("test.page", "Test page")

    def on_event(self, context, event):
        pass

    def on_unload(self, context):
        pass


class MenuTests(unittest.TestCase):
    def test_goggles_three_display_and_radio_are_visible(self):
        fixture = Path(__file__).resolve().parents[1] / "bandos_sim/fixtures/zv902-comparison.json"
        sim = Simulator(load_fixture(fixture))
        entries = {item["id"] for item in sim.menus.view()["items"]}
        self.assertIn("display", entries)
        self.assertIn("radio", entries)
        self.assertEqual(sim.menus.navigate("radio")["path"], ["home", "radio"])
        self.assertEqual(sim.menus.view()["detail"]["source"], "simulated")
        self.assertEqual(sim.menus.back()["path"], ["home"])

    def test_integra_hides_unavailable_radio(self):
        sim = Simulator()
        entries = {item["id"] for item in sim.menus.view()["items"]}
        self.assertNotIn("radio", entries)
        with self.assertRaises(ValueError):
            sim.menus.navigate("radio")

    def test_plugin_page_lifecycle_and_reset(self):
        sim = Simulator()
        sim.register(MenuPlugin())
        sim.menus.navigate("plugins")
        self.assertEqual(sim.menus.navigate("test.page")["path"][-1], "test.page")
        sim.reset()
        self.assertEqual(sim.menus.view()["path"], ["home"])
        sim.menus.navigate("plugins")
        self.assertEqual(sim.menus.navigate("test.page")["path"][-1], "test.page")
        sim.unregister("test.menu")
        self.assertEqual(sim.menus.view()["path"], ["home"])

    def test_control_contract(self):
        service = SimulatorService(Simulator())
        self.assertEqual(service.execute("menu")["title"], "BandOS")
        self.assertEqual(service.execute("navigate", {"item_id": "device"})["title"], "Device")
        self.assertEqual(service.execute("back")["title"], "BandOS")

    def test_synthetic_input_updates_menu_and_refuses_unsafe_values(self):
        service = SimulatorService(Simulator())
        service.execute("simulate", {"field": "telemetry.battery_percent", "value": 43})
        service.execute("navigate", {"item_id": "telemetry"})
        self.assertEqual(service.execute("menu")["detail"]["battery_percent"], 43)
        with self.assertRaises(ValueError):
            service.execute("simulate", {"field": "telemetry.battery_percent", "value": 101})
        with self.assertRaises(ValueError):
            service.execute("simulate", {"field": "device.model_code", "value": "ZV902"})


if __name__ == "__main__":
    unittest.main()
