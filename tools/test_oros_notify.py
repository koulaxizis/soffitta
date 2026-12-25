#!/usr/bin/env python3
"""Tests for tools/oros_notify.py with sample events. Nothing is sent: the webhook address
is unset or points at a local test server. Run: python3 tools/test_oros_notify.py"""
import datetime
import http.server
import json
import os
import sys
import tempfile
import threading
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import oros_notify as n  # noqa: E402

SHA = "a" * 40
NOW = datetime.datetime(2026, 12, 24, 20, 0, tzinfo=datetime.timezone.utc)


def run(rid, name, conclusion="success", status="completed", attempt=1):
    return {"id": rid, "name": name, "status": status, "conclusion": conclusion,
            "run_attempt": attempt, "html_url": f"https://github.com/koulaxizis/soffitta/actions/runs/{rid}"}


def rel(tag, name, when="2026-12-24T19:00:00Z", sha=SHA):
    return {"tag_name": tag, "name": name, "target_commitish": sha, "draft": False,
            "prerelease": False, "published_at": when,
            "html_url": f"https://github.com/koulaxizis/soffitta/releases/tag/{tag}"}


def job(name, conclusion, steps=3):
    return {"name": name, "conclusion": conclusion, "steps": [{}] * steps}


MAC_NO_RUNNER = [job("app / build (x, linux)", "success"), job("app / build (x, windows)", "success"),
                 job("app / build (x, macos)", "cancelled", 0), job("app / release", "success")]
REAL_FAIL = [job("app / build (x, linux)", "failure"), job("app / build (x, windows)", "success"),
             job("app / build (x, macos)", "success"), job("app / release", "failure")]
EMPTY = {"releases": [], "failures": []}


class Messages(unittest.TestCase):
    def body(self, data):
        self.assertLessEqual(len(data), 4096)
        return json.loads(data.decode("utf-8"))

    def test_issue_hostile_title(self):
        title = 'Bad"; rm -rf / $(curl x) `id`\n[Soffitta] Αποτυχία build\u2028' + "x" * 5000
        b = self.body(n.issue_message({"issue": {"number": 7, "title": title}}))
        self.assertTrue(b["text"].startswith("[Soffitta] Νέο issue #7: «Bad\"; rm -rf /"))
        self.assertNotIn("\n", b["text"])
        self.assertNotIn("\u2028", b["text"])
        self.assertTrue(b["text"].endswith("https://github.com/koulaxizis/soffitta/issues/7"))
        self.assertEqual(b["event"], "issue")
        print("issue  :", b["text"][:140])

    def test_release_summary_one_call(self):
        rs = [(f"Tool {i} 1.3.0", f"https://github.com/koulaxizis/soffitta/releases/tag/t{i}-v1.3.0") for i in range(21)]
        b = self.body(n.release_message(rs))
        self.assertTrue(b["text"].startswith("[Soffitta] Νέες εκδόσεις (21): Tool 0 1.3.0, Tool 1 1.3.0"))
        self.assertTrue(b["text"].endswith("https://github.com/koulaxizis/soffitta/releases"))
        print("release:", b["text"][:140], "…")
        one = self.body(n.release_message(rs[:1]))
        self.assertTrue(one["text"].endswith("/releases/tag/t0-v1.3.0"))

    def test_release_summary_too_long_is_cut_to_4kb(self):
        rs = [("Ω" * 60, "https://github.com/koulaxizis/soffitta/releases/tag/x")] * 200
        b = self.body(n.release_message(rs))
        self.assertTrue(b["text"].endswith(" https://github.com/koulaxizis/soffitta/releases"))

    def test_failure(self):
        b = self.body(n.failure_message([("Shutdown timer", "https://github.com/koulaxizis/soffitta/actions/runs/5")]))
        self.assertEqual(b["text"], "[Soffitta] Αποτυχία build στο main: Shutdown timer "
                                    "https://github.com/koulaxizis/soffitta/actions/runs/5")
        self.assertEqual(b["event"], "failure")
        print("failure:", b["text"])


class Round(unittest.TestCase):
    def plan(self, runs, jobs, releases, state=EMPTY):
        return n.plan_round(SHA, runs, lambda rid: jobs[rid], releases, NOW, state)

    def test_waits_until_last_run(self):
        self.assertIsNone(self.plan([run(1, "A"), run(2, "B", None, "in_progress")], {}, [rel("a-v1", "A 1")]))

    def test_round_done(self):
        runs = [run(1, "Shutdown timer"), run(2, "Junk cleaner", "cancelled"), run(3, "QR code", "failure")]
        jobs = {2: MAC_NO_RUNNER, 3: REAL_FAIL}
        releases = [rel("shutdown-v1.3.0", "Shutdown timer 1.3.0", "2026-12-24T18:00:00Z"),
                    rel("cleaner-v1.3.0", "Junk cleaner 1.3.0", "2026-12-24T19:00:00Z"),
                    rel("old-v1.0.0", "Old 1.0.0", "2026-12-20T10:00:00Z"),
                    rel("other-v1.0.0", "Other 1.0.0", sha="b" * 40)]
        r, f, key = self.plan(runs, jobs, releases)
        self.assertEqual([t for t, _, _ in r], ["shutdown-v1.3.0", "cleaner-v1.3.0"])
        self.assertEqual([x for x, _ in f], ["QR code"])  # no-Mac cancellation is not a failure
        self.assertTrue(key)

    def test_rerun_sends_only_new(self):
        runs = [run(1, "A"), run(2, "B")]
        releases = [rel("a-v1", "A 1"), rel("b-v1", "B 1")]
        r, f, key = self.plan(runs, {}, releases, {"releases": ["a-v1"], "failures": []})
        self.assertEqual([t for t, _, _ in r], ["b-v1"])
        self.assertEqual((f, key), ([], ""))

    def test_same_failure_not_twice_but_new_attempt_is(self):
        runs = [run(3, "QR code", "failure")]
        _, f, key = self.plan(runs, {3: REAL_FAIL}, [])
        _, f2, _ = self.plan(runs, {3: REAL_FAIL}, [], {"releases": [], "failures": [key]})
        self.assertEqual(f2, [])
        _, f3, _ = self.plan([run(3, "QR code", "failure", attempt=2)], {3: REAL_FAIL}, [],
                             {"releases": [], "failures": [key]})
        self.assertEqual(len(f3), 1)

    def test_cancelled_by_newer_push(self):
        jobs = {1: [job("app / build (x, linux)", "cancelled"), job("app / release", "skipped")]}
        _, f, _ = self.plan([run(1, "A", "cancelled")], jobs, [])
        self.assertEqual(f, [])


class Send(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.file = os.path.join(self.tmp, "m.json")
        with open(self.file, "wb") as fh:
            fh.write(n.failure_message([("A", "https://example.invalid/1")]))

    def test_approve_notice(self):
        data = json.loads(n.approve_message("Shutdown timer 1.5.0, Keep awake 1.3.2",
                                            "https://github.com/koulaxizis/soffitta/actions/runs/7"))
        self.assertEqual(data["event"], "approve")
        self.assertTrue(data["text"].startswith("[Soffitta] Περιμένει Approve: Shutdown timer 1.5.0"))
        self.assertTrue(data["text"].endswith("/actions/runs/7"))

    def test_round_is_the_release_round(self):
        self.assertEqual(n.tool_workflow_paths(), {".github/workflows/release-round.yml"})

    def test_no_address_skips_quietly(self):
        os.environ.pop("OROS_WEBHOOK_URL", None)
        self.assertEqual(n.send(self.file), 0)
        self.assertEqual(n.main(["x", "send", self.file]), 0)

    def test_local_server_gets_json_and_address_not_logged(self):
        got = {}

        class H(http.server.BaseHTTPRequestHandler):
            def do_POST(self):
                got["body"] = self.rfile.read(int(self.headers["Content-Length"]))
                got["type"] = self.headers["Content-Type"]
                self.send_response(204)
                self.end_headers()

            def log_message(self, *a):
                pass

        srv = http.server.HTTPServer(("127.0.0.1", 0), H)
        threading.Thread(target=srv.handle_request, daemon=True).start()
        os.environ["OROS_WEBHOOK_URL"] = f"http://127.0.0.1:{srv.server_port}/secret-path"
        try:
            self.assertEqual(n.send(self.file), n.SENT)
        finally:
            os.environ.pop("OROS_WEBHOOK_URL", None)
            srv.server_close()
        self.assertTrue(json.loads(got["body"])["text"].startswith("[Soffitta] Αποτυχία build στο main: A"))
        self.assertIn("application/json", got["type"])

    def test_unreachable_address_fails_without_printing_it(self):
        import io
        import contextlib
        os.environ["OROS_WEBHOOK_URL"] = "http://127.0.0.1:9/secret-path"
        buf = io.StringIO()
        try:
            with contextlib.redirect_stdout(buf):
                self.assertEqual(n.send(self.file), 1)
        finally:
            os.environ.pop("OROS_WEBHOOK_URL", None)
        self.assertNotIn("secret-path", buf.getvalue())
        self.assertNotIn("127.0.0.1", buf.getvalue())


if __name__ == "__main__":
    unittest.main(verbosity=1)
