import asyncio
import importlib.util
import json
import os
import sys
import tempfile
import time
import types
import unittest
from pathlib import Path


def load_addon_module():
    # Provide minimal mitmproxy stubs so unit tests run cleanly in CI without pip-installing mitmproxy
    if "mitmproxy" not in sys.modules:
        mitm_mod = types.ModuleType("mitmproxy")
        http_mod = types.ModuleType("mitmproxy.http")
        tls_mod = types.ModuleType("mitmproxy.tls")

        class HTTPFlow:
            pass

        class Response:
            def __init__(self, status_code: int, content: bytes, headers: dict):
                self.status_code = status_code
                self.content = content
                self.headers = headers
                self.timestamp_end = time.time()

            @staticmethod
            def make(status, content, headers):
                return Response(status, content, headers)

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
        self.timestamp_start = time.time()


class DummyFlow:
    def __init__(self, url: str, method: str = "GET"):
        self.request = DummyRequest(url, method)
        self.response = None
        self.metadata = {}
        self.killed = False

    def kill(self):
        self.killed = True


class TestMitmproxyAddon(unittest.TestCase):
    def setUp(self):
        self.mod = load_addon_module()
        self.tmp = tempfile.TemporaryDirectory()
        self.rules_file = Path(self.tmp.name) / "rules.json"
        self.events_file = Path(self.tmp.name) / "events.jsonl"
        self.mod.RULES_FILE = str(self.rules_file)
        self.mod.EVENTS_FILE = str(self.events_file)

    def tearDown(self):
        self.tmp.cleanup()

    def _write_rules(self, rules: list[dict]):
        self.rules_file.write_text(json.dumps(rules), encoding="utf-8")
        future = time.time() + 2
        os.utime(self.rules_file, (future, future))

    def _read_events(self) -> list[dict]:
        if not self.events_file.exists():
            return []
        return [
            json.loads(line)
            for line in self.events_file.read_text(encoding="utf-8").splitlines()
            if line.strip()
        ]

    def test_rule_matching_wildcard_and_method(self):
        self._write_rules([{"enabled": True, "url_pattern": "/api/", "method": "POST", "mock_status": 500}])
        addon = self.mod.MobiTetherAddon()
        self.assertIsNotNone(addon._match_rule(DummyFlow("https://example.com/api/v1/auth", "POST")))
        self.assertIsNone(addon._match_rule(DummyFlow("https://example.com/api/v1/auth", "GET")))
        self.assertIsNone(addon._match_rule(DummyFlow("https://example.com/static/a.png", "POST")))

    def test_disabled_rule_does_not_apply(self):
        self._write_rules([{"enabled": False, "url_pattern": "*", "mock_status": 503}])
        addon = self.mod.MobiTetherAddon()
        flow = DummyFlow("https://api.example.com/v1/login", "POST")
        asyncio.run(addon.request(flow))
        self.assertIsNone(flow.response)

    def test_matching_rule_mocks_response(self):
        self._write_rules([
            {
                "name": "login-outage",
                "enabled": True,
                "url_pattern": "api.example.com/v1/login",
                "method": "POST",
                "mock_status": 503,
                "mock_body": '{"error":"service_unavailable"}',
                "mock_content_type": "application/json",
            }
        ])
        addon = self.mod.MobiTetherAddon()
        flow = DummyFlow("https://api.example.com/v1/login", "POST")
        asyncio.run(addon.request(flow))
        self.assertIsNotNone(flow.response)
        self.assertEqual(flow.response.status_code, 503)
        self.assertIn(b"service_unavailable", flow.response.content)
        self.assertTrue(flow.metadata.get("mobitether_mocked"))

    def test_drop_connection_kills_flow_and_emits_chaos_event(self):
        self._write_rules([{"name": "offline-drop", "enabled": True, "url_pattern": "*", "drop_connection": True}])
        addon = self.mod.MobiTetherAddon()
        flow = DummyFlow("https://api.example.com/v1/sync", "GET")
        asyncio.run(addon.request(flow))
        self.assertTrue(flow.killed)
        events = self._read_events()
        self.assertEqual(len(events), 1)
        self.assertEqual(events[0]["kind"], "chaos_dropped")
        self.assertEqual(events[0]["chaos_applied"], "offline-drop")

    def test_delay_rule_is_non_blocking_async(self):
        self._write_rules([{"name": "slow-3g", "enabled": True, "url_pattern": "*", "delay_ms": 60}])
        addon = self.mod.MobiTetherAddon()

        async def run_two_concurrent():
            t0 = time.monotonic()
            await asyncio.gather(
                addon.request(DummyFlow("https://a.example.com")),
                addon.request(DummyFlow("https://b.example.com")),
            )
            return time.monotonic() - t0

        elapsed = asyncio.run(run_two_concurrent())
        # Two concurrent 60ms delays must complete well under 115ms (proving non-blocking event loop)
        self.assertGreaterEqual(elapsed, 0.05)
        self.assertLess(elapsed, 0.115)

    def test_rules_hot_reload_when_file_changes_on_disk(self):
        self._write_rules([])
        addon = self.mod.MobiTetherAddon()
        self.assertIsNone(addon._match_rule(DummyFlow("https://api.example.com/v1/x", "GET")))
        self._write_rules([{"enabled": True, "url_pattern": "/v1/x"}])
        self.assertIsNotNone(addon._match_rule(DummyFlow("https://api.example.com/v1/x", "GET")))

    def test_missing_rules_file_does_not_crash(self):
        addon = self.mod.MobiTetherAddon()
        self.assertIsNone(addon._match_rule(DummyFlow("https://api.example.com/health", "GET")))

    def test_partial_rules_write_does_not_crash_and_recovers(self):
        self._write_rules([{"url_pattern": "*", "mock_status": 503}])
        addon = self.mod.MobiTetherAddon()
        flow = DummyFlow("https://api.example.com/health")
        self.assertIsNotNone(addon._match_rule(flow))
        self.rules_file.write_text('[{"url_pattern":', encoding="utf-8")
        self.assertIsNone(addon._match_rule(flow))
        self._write_rules([{"url_pattern": "*", "mock_status": 500}])
        self.assertEqual(addon._match_rule(flow)["mock_status"], 500)

    def test_honest_tls_pinning_event_emitted(self):
        addon = self.mod.MobiTetherAddon()

        class DummyClient:
            sni = "149.154.167.51"

        class DummyContext:
            client = DummyClient()

        class DummyTlsData:
            context = DummyContext()

        addon.tls_failed_client(DummyTlsData())
        events = self._read_events()
        self.assertEqual(len(events), 1)
        self.assertEqual(events[0]["kind"], "tls_pinned")
        self.assertTrue(events[0]["tls_pinned"])
        self.assertIn("149.154.167.51", events[0]["url"])


if __name__ == "__main__":
    unittest.main()
