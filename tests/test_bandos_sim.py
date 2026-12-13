import unittest
from pathlib import Path

from bandos_sim.cli import load_plugin
from bandos_sim.control import SimulatorService
from bandos_sim.core import Simulator
from bandos_sim.schema import SCHEMA_VERSION
from bandos_sim.examples.heartbeat_plugin import HeartbeatPlugin


class SimulatorTests(unittest.TestCase):
    def test_example_plugin_loads_from_file(self):
        path = Path(__file__).resolve().parents[1] / "bandos_sim/examples/heartbeat_plugin.py"
        sim = Simulator()
        sim.register(load_plugin(str(path)))
        sim.advance(250)
        self.assertIn("heartbeat", [event["event_type"] for event in sim.events()])

    def test_deterministic_state_and_reset(self):
        sim = Simulator()
        sim.advance(1000)
        self.assertEqual(sim.snapshot().now_ms, 1000)
        sim.reset()
        self.assertEqual(sim.snapshot().now_ms, 0)
        self.assertEqual(sim.state_dict()["device"]["model_code"], "ZV901")

    def test_plugin_lifecycle_and_events(self):
        sim = Simulator()
        sim.register(HeartbeatPlugin())
        sim.advance(250)
        event_types = [event["event_type"] for event in sim.events()]
        self.assertIn("plugin.loaded", event_types)
        self.assertIn("heartbeat", event_types)


class ControlTests(unittest.TestCase):
    def test_allowlisted_commands(self):
        service = SimulatorService(Simulator())
        self.assertIn("ZV901", service.execute("state")["state"]["device"]["model_code"])
        with self.assertRaises(ValueError):
            service.execute("run_shell")

    def test_schema_is_versioned_and_safe(self):
        service = SimulatorService(Simulator())
        schema = service.execute("schema")
        self.assertEqual(schema["schema_version"], SCHEMA_VERSION)
        self.assertFalse(schema["security"]["arbitrary_shell"])

    def test_event_injection(self):
        service = SimulatorService(Simulator())
        service.execute("emit_event", {"event_type": "test.signal", "payload": {"value": 7}})
        events = service.execute("events")["events"]
        self.assertEqual(events[-1]["event_type"], "test.signal")


if __name__ == "__main__":
    unittest.main()
