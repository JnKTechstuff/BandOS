import json
import threading
import unittest
from http.server import ThreadingHTTPServer
from urllib.error import HTTPError
from urllib.request import Request, urlopen

from bandos_sim.control import SimulatorService, make_handler
from bandos_sim.core import Simulator


class AppLaunchTests(unittest.TestCase):
    def test_menu_page_and_control_endpoints(self):
        server = ThreadingHTTPServer(("127.0.0.1", 0), make_handler(SimulatorService(Simulator())))
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        base = f"http://127.0.0.1:{server.server_address[1]}"
        try:
            with urlopen(base + "/ui", timeout=2) as response:
                self.assertIn(b"BandOS Simulator", response.read())
            with self.assertRaises(HTTPError) as error:
                urlopen(base + "/reset", timeout=2)
            self.assertEqual(error.exception.code, 400)
            request = Request(base + "/", data=json.dumps({
                "command": "navigate", "args": {"item_id": "device"}
            }).encode(), headers={"Content-Type": "application/json"})
            with urlopen(request, timeout=2) as response:
                self.assertEqual(json.load(response)["title"], "Device")
        finally:
            server.shutdown()
            server.server_close()
            thread.join(timeout=2)


if __name__ == "__main__":
    unittest.main()
