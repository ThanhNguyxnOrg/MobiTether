import importlib.util
import json
import os
import sys
import tempfile
import types
import unittest
from pathlib import Path


def load_addon_module():
    # Provide minimal mitmproxy stubs so unit tests run in CI without pip-installing mitmproxy
    if "mitmproxy" not in sys.modules:
        mitm_mod = types.ModuleType("mitmproxy")
        http_mod = types.ModuleType("mitmproxy.http")
        tls_mod = types.ModuleType("mitmproxy.tls")

        class HTTPFlow:
            pass

        class Response:
            @staticmethod
            def make(status, content, headers):
                return {"status": status, "content": content, "headers": headers}

        class TlsData:
            pass

        http_mod.HTTPFlow = HTTPFlow
        http_mod.Response = Response
        tls_mod.TlsData = TlsData
        mitm_mod.http = http_mod
        mitm_mod.tls = tls_mod
        sys.modules["mitmproxy"] = mitm_mod
        sys.modules["mitmproxy.http"] = http_mod
        sys.modules["mitmproxy.tls"] = tls_mod

    addon_path = Path(__file__).parent / "addon.py"
    spec = importlib.util.spec_from_file_location("mobitether_addon", addon_path)
    mod = importlib.util.module_from_spec(spec)
    assert spec and spec.loader
    spec.loader.exec_module(mod)
    return mod


class DummyRequest:
    def __init__(self, url: str, method: str = "GET"):
        self.pretty_url = url
        self.method = method


class DummyFlow:
    def __init__(self, url: str, method: str = "GET"):
        self.request = DummyRequest(url, method)


class TestMitmproxyAddon(unittest.TestCase):
    def test_rule_matching_wildcard_and_method(self):
        mod = load_addon_module()
        with tempfile.TemporaryDirectory() as tmp:
            rules_file = Path(tmp) / "rules.json"
            events_file = Path(tmp) / "events.jsonl"
            rules_file.write_text(
                json.dumps([{"enabled": True, "url_pattern": "/api/", "method": "POST", "mock_status": 500}]),
                encoding="utf-8",
            )
            mod.RULES_FILE = str(rules_file)
            mod.EVENTS_FILE = str(events_file)
            addon = mod.MobiTetherAddon()
            self.assertIsNotNone(addon._match_rule(DummyFlow("https://example.com/api/v1/auth", "POST")))
            self.assertIsNone(addon._match_rule(DummyFlow("https://example.com/api/v1/auth", "GET")))
            self.assertIsNone(addon._match_rule(DummyFlow("https://example.com/static/a.png", "POST")))

    def test_honest_tls_pinning_event_emitted(self):
        mod = load_addon_module()
        with tempfile.TemporaryDirectory() as tmp:
            events_file = Path(tmp) / "events.jsonl"
            mod.EVENTS_FILE = str(events_file)
            addon = mod.MobiTetherAddon()

            class DummyClient:
                sni = "149.154.167.51"

            class DummyContext:
                client = DummyClient()

            class DummyTlsData:
                context = DummyContext()

            addon.tls_failed_client(DummyTlsData())
            lines = events_file.read_text(encoding="utf-8").strip().splitlines()
            self.assertEqual(len(lines), 1)
            ev = json.loads(lines[0])
            self.assertEqual(ev["kind"], "tls_pinned")
            self.assertTrue(ev["tls_pinned"])
            self.assertIn("149.154.167.51", ev["url"])


if __name__ == "__main__":
    unittest.main()
