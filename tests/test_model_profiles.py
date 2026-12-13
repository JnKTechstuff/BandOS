import unittest

from bandos_sim.model_profiles import profile_for_code, profile_for_identity


class ModelProfileTests(unittest.TestCase):
    def test_integra_and_goggles_two_share_transport_family(self):
        integra = profile_for_code("zv901")
        goggles_two = profile_for_code("ZV900")
        self.assertEqual(integra.transport_family, goggles_two.transport_family)

    def test_goggles_three_is_separate_reference_path(self):
        profile = profile_for_identity("E3T ZV902 SIMULATED")
        self.assertEqual(profile.transport_family, "adb-receiver-research")
        self.assertIn("radio.research", profile.known_capabilities)

    def test_unknown_model_is_not_guessed(self):
        self.assertIsNone(profile_for_identity("E3T ZV999"))
        self.assertIsNone(profile_for_identity("E3T ZV9020"))
