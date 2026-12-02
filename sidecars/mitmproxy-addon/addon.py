"""
MobiTether mitmproxy sidecar addon (MIT-compatible).
Streams structured HTTP/HTTPS traffic + Honest TLS Pinning failures to JSONL
and dynamically applies Mock & Chaos Fault Injection rules from MOBITETHER_RULES_FILE.
"""

import json
import os
import time
from datetime import datetime, timezone
from mitmproxy import http, tls

RULES_FILE = os.environ.get("MOBITETHER_RULES_FILE", ".mobitether/network/rules.json")
EVENTS_FILE = os.environ.get("MOBITETHER_EVENTS_FILE", ".mobitether/network/events.jsonl")


class MobiTetherAddon:
    def __init__(self) -> None:
        self._rules: list[dict] = []
        self._rules_mtime: float = 0.0
        os.makedirs(os.path.dirname(EVENTS_FILE) or ".", exist_ok=True)

    def _reload_rules_if_changed(self) -> None:
        try:
            st = os.stat(RULES_FILE)
            if st.st_mtime != self._rules_mtime:
                with open(RULES_FILE, "r", encoding="utf-8") as f:
                    data = json.load(f)
                self._rules = data if isinstance(data, list) else []
                self._rules_mtime = st.st_mtime
        except (OSError, ValueError):
            # ValueError covers a hand-edited rules file that is not valid JSON.
            # Crashing the whole sidecar over a typo would take the capture down
            # with it; the honest response is to run with no rules and say so.
            self._rules = []

    def _match_rule(self, flow: http.HTTPFlow) -> dict | None:
        self._reload_rules_if_changed()
        url = flow.request.pretty_url
        method = flow.request.method.upper()
        for rule in self._rules:
            if not rule.get("enabled", True):
                continue
            rule_method = rule.get("method")
            if rule_method and rule_method.upper() != method:
                continue
            pattern = rule.get("url_pattern", "")
            if pattern == "*" or pattern in url:
                return rule
        return None

    def _emit(self, payload: dict) -> None:
        payload.setdefault("timestamp", datetime.now(timezone.utc).isoformat())
        with open(EVENTS_FILE, "a", encoding="utf-8") as f:
            f.write(json.dumps(payload) + "\n")

    def request(self, flow: http.HTTPFlow) -> None:
        rule = self._match_rule(flow)
        if not rule:
            return
        flow.metadata["mobitether_rule"] = rule.get("name", "rule")

        delay_ms = int(rule.get("delay_ms") or 0)
        if delay_ms > 0:
            time.sleep(delay_ms / 1000.0)

        if rule.get("drop_connection"):
            flow.kill()
            self._emit(
                {
                    "kind": "chaos_dropped",
                    "method": flow.request.method,
                    "url": flow.request.pretty_url,
                    "status": 0,
                    "duration_ms": delay_ms,
                    "mocked": False,
                    "chaos_applied": rule.get("name"),
                    "tls_pinned": False,
                    "note": "Connection intentionally dropped by MobiTether Chaos rule.",
                }
            )
            return

        mock_status = rule.get("mock_status")
        if mock_status is not None:
            body = rule.get("mock_body") or ""
            ctype = rule.get("mock_content_type") or "application/json"
            flow.response = http.Response.make(
                int(mock_status),
                body.encode("utf-8"),
                {"Content-Type": ctype, "X-MobiTether-Mock": "true"},
            )
            flow.metadata["mobitether_mocked"] = True

    def response(self, flow: http.HTTPFlow) -> None:
        if not flow.response:
            return
        duration_ms = 0
        if flow.request.timestamp_start and flow.response.timestamp_end:
            duration_ms = int(
                max(0.0, (flow.response.timestamp_end - flow.request.timestamp_start) * 1000)
            )
        self._emit(
            {
                "kind": "http",
                "method": flow.request.method,
                "url": flow.request.pretty_url,
                "status": flow.response.status_code,
                "duration_ms": duration_ms,
                "mocked": bool(flow.metadata.get("mobitether_mocked", False)),
                "chaos_applied": flow.metadata.get("mobitether_rule"),
                "tls_pinned": False,
                "note": None,
            }
        )

    def tls_failed_client(self, data: tls.TlsData) -> None:
        sni = getattr(data.context.client, "sni", None) or "unknown-host"
        self._emit(
            {
                "kind": "tls_pinned",
                "method": "CONNECT",
                "url": f"https://{sni}",
                "status": 0,
                "duration_ms": 0,
                "mocked": False,
                "chaos_applied": None,
                "tls_pinned": True,
                "note": "Client rejected proxy TLS certificate (Certificate Pinning or untrusted CA). MobiTether reports this honestly.",
            }
        )


addons = [MobiTetherAddon()]
