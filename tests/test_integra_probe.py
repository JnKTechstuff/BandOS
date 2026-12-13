import unittest

from integra_probe import SimulatedIntegra, parse_identity, validate_frame_size


class ProtocolTests(unittest.TestCase):
    def test_parses_integra_identity(self):
        identity = parse_identity("E3T ZV901 AC Feb 27 2025|04:28:11")
        self.assertTrue(identity.is_integra)
        self.assertEqual(identity.model_code, "ZV901")

    def test_rejects_other_model_for_integra_use(self):
        identity = parse_identity("E3T ZV902")
        self.assertFalse(identity.is_integra)

    def test_frame_guard(self):
        validate_frame_size(56_000)
        with self.assertRaises(ValueError):
            validate_frame_size(56_001)


class SimulatorTests(unittest.TestCase):
    def test_safe_virtual_flight_sequence(self):
        device = SimulatedIntegra()
        identity = device.connect()
        self.assertTrue(identity.is_integra)
        device.enter_virtual_flight()
        device.send_encoded_frame(32_000)
        self.assertEqual(device.sent_frames, [32_000])

    def test_simulator_requires_virtual_flight(self):
        device = SimulatedIntegra()
        device.connect()
        with self.assertRaises(RuntimeError):
            device.send_encoded_frame(1_000)


if __name__ == "__main__":
    unittest.main()
