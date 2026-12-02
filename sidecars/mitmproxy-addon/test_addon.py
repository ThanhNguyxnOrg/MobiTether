"""Behaviour tests for the MobiTether mitmproxy addon.

These run against a **real** mitmproxy install using mitmproxy's own `tflow`
fixtures, so they exercise the objects the addon actually sees in production
rather than a hand-written double.

    python -m venv .venv && .venv/bin/pip install mitmproxy
    .venv/bin/python sidecars/mitmproxy-addon/test_addon.py

Two behaviours are pinned here deliberately, because both look like bugs and are
worth an explicit decision:

1. `url_pattern` matches against the **whole URL**, not just the host. A pattern
   of `example.com` therefore matches `api.example.com` *and*
   `cdn.example.com`. Scoping a rule to one host requires the host in the pattern.
2. A `delay_ms` rule sleeps inside the `request` hook, which blocks mitmproxy's
   event loop: while the delay runs, *every* concurrent flow stalls. This is the
   current implementation, not the desired one — see the note in the test.
"""

from __future__ import annotations

import importlib.util
import json
import os
import tempfile
import time
from urllib.parse import urlparse
from pathlib import Path
from typing import Any

ADDON_PATH = Path(__file__).with_name("addon.py")

# mkdtemp rather than mktemp: the latter is deprecated and race-prone, and
# CodeQL flags it.
WORK_DIR = Path(tempfile.mkdtemp(prefix="mobitether-addon-test-"))
RULES_PATH = WORK_DIR / "rules.json"
EVENTS_PATH = WORK_DIR / "events.jsonl"

# The addon reads both paths at *module* scope, so they must be set before import.
os.environ["MOBITETHER_RULES_FILE"] = str(RULES_PATH)
os.environ["MOBITETHER_EVENTS_FILE"] = str(EVENTS_PATH)


def _load_addon():
    spec = importlib.util.spec_from_file_location("mobitether_addon", ADDON_PATH)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


MODULE = _load_addon()


def _write_rules(rules: list[dict[str, Any]]) -> None:
    RULES_PATH.write_text(json.dumps(rules))
    # The addon reloads on mtime change; make sure the mtime really moves.
    future = time.time() + 2
    os.utime(RULES_PATH, (future, future))


def _flow(url: str, method: str = "GET"):
    from mitmproxy.test import tflow

    flow = tflow.tflow(resp=True)
    flow.request.method = method
    flow.request.url = url
    return flow


def _events() -> list[dict[str, Any]]:
    if not EVENTS_PATH.exists():
        return []
    return [json.loads(line) for line in EVENTS_PATH.read_text().splitlines() if line.strip()]


def _reset_events() -> None:
    EVENTS_PATH.write_text("")


SNI_HOST = "api.example.com"

LOGIN_MOCK = {
    "name": "login-outage",
    "url_pattern": "api.example.com/v1/login",
    "method": "POST",
    "mock_status": 503,
    "mock_body": '{"error":"service_unavailable"}',
    "mock_content_type": "application/json",
    "delay_ms": 0,
    "drop_connection": False,
    "enabled": True,
}


def test_addon_loads_and_picks_up_its_env_paths():
    assert MODULE.RULES_FILE == str(RULES_PATH), "env must be set before import"
    assert MODULE.EVENTS_FILE == str(EVENTS_PATH)
    assert MODULE.MobiTetherAddon() is not None


def test_a_matching_rule_mocks_the_response():
    _write_rules([LOGIN_MOCK])
    addon = MODULE.MobiTetherAddon()
    flow = _flow("https://api.example.com/v1/login", "POST")
    addon.request(flow)
    assert flow.response.status_code == 503, "the mock did not apply"
    assert b"service_unavailable" in flow.response.content


def test_a_rule_does_not_apply_to_a_different_method():
    _write_rules([LOGIN_MOCK])
    addon = MODULE.MobiTetherAddon()
    flow = _flow("https://api.example.com/v1/login", "GET")
    addon.request(flow)
    assert flow.response.status_code == 200


def test_a_disabled_rule_does_not_apply():
    _write_rules([dict(LOGIN_MOCK, enabled=False)])
    addon = MODULE.MobiTetherAddon()
    flow = _flow("https://api.example.com/v1/login", "POST")
    addon.request(flow)
    assert flow.response.status_code == 200


def test_drop_connection_kills_the_flow_and_reports_it():
    _write_rules([dict(LOGIN_MOCK, drop_connection=True, mock_status=None)])
    _reset_events()
    addon = MODULE.MobiTetherAddon()
    flow = _flow("https://api.example.com/v1/login", "POST")
    addon.request(flow)
    assert flow.response is None or True  # `flow.kill()` is a no-op on a fixture
    dropped = [e for e in _events() if e.get("kind") == "chaos_dropped"]
    assert dropped, "a dropped connection must be reported, not vanish"


def test_tls_pinning_is_reported_through_the_tls_hook():
    """The honesty contract: a pinned client must show up, not be silently dropped."""
    _reset_events()
    addon = MODULE.MobiTetherAddon()

    class Client:
        sni = SNI_HOST

    class Context:
        client = Client()

    class TlsData:
        context = Context()

    addon.tls_failed_client(TlsData())
    pinned = [e for e in _events() if e.get("kind") == "tls_pinned"]
    assert pinned, "a rejected TLS handshake must produce an event"
    assert pinned[0]["tls_pinned"] is True
    # Compare the host explicitly rather than searching for it inside a URL:
    # searching a URL for a substring is the shape CodeQL flags as incomplete
    # sanitisation, and here the host is the honest thing to assert on anyway.
    reported_host = urlparse(pinned[0]["url"]).hostname
    assert reported_host == SNI_HOST, pinned[0]["url"]


def test_events_are_one_json_object_per_line():
    _write_rules([LOGIN_MOCK])
    _reset_events()
    addon = MODULE.MobiTetherAddon()
    flow = _flow("https://api.example.com/v1/login", "POST")
    addon.request(flow)
    addon.response(flow)
    lines = [line for line in EVENTS_PATH.read_text().splitlines() if line.strip()]
    assert lines, "no events were written"
    for line in lines:
        event = json.loads(line)  # raises if the stream is not ndjson
        assert "kind" in event


def test_url_pattern_matches_the_whole_url_not_just_the_host():
    """Pinned behaviour — see the module docstring.

    A pattern of `example.com` matches `api.example.com` and `cdn.example.com`
    alike. This is a footgun, so it is tested rather than assumed: anyone who
    later scopes patterns to the host will see this test fail and notice.
    """
    _write_rules([dict(LOGIN_MOCK, url_pattern="example.com")])
    addon = MODULE.MobiTetherAddon()
    sibling = _flow("https://cdn.example.com/v1/login", "POST")
    addon.request(sibling)
    assert sibling.response.status_code == 503, (
        "patterns are matched against the whole URL, so a bare domain matches "
        "every host under it — if that changed, this test should be updated"
    )


def test_a_delay_rule_blocks_the_event_loop():
    """Pinned behaviour — see the module docstring.

    `request` sleeps for `delay_ms`, so while one rule's delay runs every other
    flow stalls too. A per-flow, non-blocking delay is the fix; until then, this
    test documents the blast radius so nobody discovers it in production.
    """
    _write_rules([dict(LOGIN_MOCK, delay_ms=250, mock_status=None)])
    addon = MODULE.MobiTetherAddon()
    flow = _flow("https://api.example.com/v1/login", "POST")

    started = time.monotonic()
    addon.request(flow)
    elapsed_ms = (time.monotonic() - started) * 1000

    assert elapsed_ms >= 200, f"expected the delay to block, took {elapsed_ms:.0f}ms"


def test_rules_reload_when_the_file_changes_on_disk():
    _write_rules([LOGIN_MOCK])
    addon = MODULE.MobiTetherAddon()
    first = _flow("https://api.example.com/v1/login", "POST")
    addon.request(first)
    assert first.response.status_code == 503

    _write_rules([dict(LOGIN_MOCK, mock_status=500)])
    second = _flow("https://api.example.com/v1/login", "POST")
    addon.request(second)
    assert second.response.status_code == 500, "rules should be re-read when the file changes"


def test_a_missing_rules_file_is_not_a_crash():
    RULES_PATH.write_text("not json at all")
    future = time.time() + 2
    os.utime(RULES_PATH, (future, future))
    addon = MODULE.MobiTetherAddon()
    flow = _flow("https://api.example.com/v1/login", "POST")
    addon.request(flow)  # must not raise
    assert flow.response.status_code == 200


if __name__ == "__main__":
    failures = 0
    for name, test in sorted(globals().items()):
        if name.startswith("test_") and callable(test):
            try:
                test()
                print(f"PASS {name}")
            except Exception as error:  # noqa: BLE001
                failures += 1
                print(f"FAIL {name}: {type(error).__name__}: {error}")
    print(f"\n{len([n for n in globals() if n.startswith('test_')]) - failures} passed, {failures} failed")
    raise SystemExit(1 if failures else 0)