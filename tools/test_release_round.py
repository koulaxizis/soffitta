#!/usr/bin/env python3
"""Tests for tools/release_round.py. No network, nothing published.
Run: python3 tools/test_release_round.py"""
import datetime
import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import release_round as r  # noqa: E402

NOW = datetime.datetime(2026, 12, 25, 12, 0, tzinfo=datetime.timezone.utc)
TOOLS = [{"app": "awake", "file": "Awake", "title": "Keep awake", "workflow": "awake.yml"},
         {"app": "check", "file": "Check", "title": "File check", "workflow": "check.yml"},
         {"app": "shutdown", "file": "Shutdown", "title": "Shutdown timer", "workflow": "shutdown.yml"}]
VERSIONS = {"awake": "1.3.2", "check": "1.3.0", "shutdown": "1.5.0"}
TAGS = {"awake-v1.3.1", "awake-v1.3.0", "check-v1.3.0", "shutdown-v1.4.0", "shutdown-v1.10.0-x"}


def job(name, conclusion, steps=5):
    return {"name": name, "conclusion": conclusion, "steps": [{}] * steps}


class Registry(unittest.TestCase):
    def test_real_workflows(self):
        tools = r.registry()
        self.assertEqual(len(tools), 22)
        by = {t["app"]: t for t in tools}
        self.assertEqual(by["shutdown"]["title"], "Shutdown timer")
        self.assertEqual(by["hub"]["file"], "Hub")
        self.assertEqual(by["hub"]["kind"], "app")
        self.assertEqual(by["cli"], dict(r.CLI))
        for t in tools:
            self.assertRegex(r.version_of(t["app"]), r"^\d+\.\d+\.\d+$")

    def test_no_tool_workflow_publishes_on_push(self):
        for t in r.registry():
            with open(os.path.join(r.ROOT, ".github", "workflows", t["workflow"]), encoding="utf-8") as f:
                text = f.read()
            self.assertNotIn("push:", text, t["workflow"])
            self.assertNotIn("contents: write", text, t["workflow"])

    def test_app_yml_has_no_release_job(self):
        for name in ("app.yml", "cli.yml"):
            with open(os.path.join(r.ROOT, ".github", "workflows", name), encoding="utf-8") as f:
                text = f.read()
            self.assertNotIn("release:", text, name)
            self.assertNotIn("contents: write", text, name)
            self.assertNotIn("gh release", text, name)
            self.assertIn("workflow_call:", text, name)

    def test_cli_version_from_cargo(self):
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(os.path.join(d, "apps", "cli"))
            with open(os.path.join(d, "apps", "cli", "Cargo.toml"), "w") as f:
                f.write('[package]\nname = "soffitta-cli"\nversion = "1.2.3"\n\n[dependencies]\nx = { version = "9.9.9" }\n')
            self.assertEqual(r.version_of("cli", d), "1.2.3")

    def test_round_builds_cli_with_cli_yml(self):
        for name, ref in (("release-round.yml", None), ("mac-later.yml", "cli_tag")):
            with open(os.path.join(r.ROOT, ".github", "workflows", name), encoding="utf-8") as f:
                text = f.read()
            self.assertIn("uses: ./.github/workflows/cli.yml", text, name)
            if ref:
                self.assertIn(f"ref: ${{{{ needs.find.outputs.{ref} }}}}", text)


class Plan(unittest.TestCase):
    def test_push_builds_only_new_versions(self):
        out, publish = r.plan(TOOLS, VERSIONS, TAGS, "push", "refs/heads/main", False, set())
        self.assertEqual([t["app"] for t in out], ["awake", "shutdown"])
        self.assertTrue(publish)
        self.assertEqual(out[0]["previous"], "1.3.1")
        self.assertEqual(out[1]["previous"], "1.4.0")  # odd tag names are ignored

    def test_push_with_nothing_new_does_nothing(self):
        tags = TAGS | {"awake-v1.3.2", "shutdown-v1.5.0"}
        self.assertEqual(r.plan(TOOLS, VERSIONS, tags, "push", "refs/heads/main", False, set()), ([], False))

    def test_pull_request_is_a_dry_run_and_never_publishes(self):
        out, publish = r.plan(TOOLS, VERSIONS, TAGS, "pull_request", "refs/pull/9/merge", False, set())
        self.assertFalse(publish)
        self.assertEqual([t["app"] for t in out], ["awake", "shutdown"])

    def test_dry_run_with_nothing_new_builds_check(self):
        tags = TAGS | {"awake-v1.3.2", "shutdown-v1.5.0"}
        out, publish = r.plan(TOOLS, VERSIONS, tags, "pull_request", "refs/pull/9/merge", False, set())
        self.assertEqual([t["app"] for t in out], ["check"])
        self.assertFalse(publish)

    def test_manual_dry_run_and_real_run(self):
        out, publish = r.plan(TOOLS, VERSIONS, TAGS, "workflow_dispatch", "refs/heads/main", True, {"check"})
        self.assertEqual(([t["app"] for t in out], publish), (["check"], False))
        out, publish = r.plan(TOOLS, VERSIONS, TAGS, "workflow_dispatch", "refs/heads/main", False, {"check", "awake"})
        self.assertEqual(([t["app"] for t in out], publish), (["awake"], True))  # check is out already

    def test_manual_run_on_a_branch_never_publishes(self):
        _, publish = r.plan(TOOLS, VERSIONS, TAGS, "workflow_dispatch", "refs/heads/x", False, set())
        self.assertFalse(publish)


class Decide(unittest.TestCase):
    CHOSEN = [dict(TOOLS[0], version="1.3.2", tag="awake-v1.3.2", previous="1.3.1"),
              dict(TOOLS[1], version="1.3.0", tag="check-v1.3.0", previous=""),
              dict(TOOLS[2], version="1.5.0", tag="shutdown-v1.5.0", previous="1.4.0")]

    def test_cli_needs_arm64_too(self):
        cli = dict(r.CLI, version="1.0.0", tag="cli-v1.0.0")
        jobs = [job("cli / build (cli, linux)", "success"), job("cli / build (cli, windows)", "success"),
                job("cli / build (cli, linux-arm64)", "failure"), job("cli / build (cli, macos)", "success")]
        ok, out = r.decide([cli], r.job_states(jobs))
        self.assertEqual(ok, [])
        self.assertIn("arm64", out[0][1])
        jobs[2] = job("cli / build (cli, linux-arm64)", "success")
        jobs[3] = job("cli / build (cli, macos)", "cancelled", 0)
        ok, out = r.decide([cli], r.job_states(jobs))
        self.assertEqual([t["mac"] for t in ok], [False])

    def test_plan_splits_cli_from_apps(self):
        tools = TOOLS + [dict(r.CLI)]
        out, publish = r.plan(tools, dict(VERSIONS, cli="1.0.0"), TAGS, "push", "refs/heads/main", False, set())
        self.assertIn("cli", [t["app"] for t in out])
        self.assertTrue(publish)

    def test_states_from_job_names(self):
        jobs = [job("awake / build (awake, linux)", "success"),
                job("shutdown-v1.5.0 / build (shutdown, macos) shutdown-v1.5.0", "failure"),
                job("plan", "success")]
        self.assertEqual(r.job_states(jobs), {"awake": {"linux": ("success", 5)},
                                              "shutdown": {"macos": ("failure", 5)}})

    def test_one_failed_tool_does_not_hold_the_others(self):
        jobs = [job("awake / build (awake, linux)", "success"),
                job("awake / build (awake, windows)", "success"),
                job("awake / build (awake, macos)", "cancelled", 0),
                job("check / build (check, linux)", "success"),
                job("check / build (check, windows)", "failure"),
                job("check / build (check, macos)", "success"),
                job("shutdown / build (shutdown, linux)", "success"),
                job("shutdown / build (shutdown, windows)", "success"),
                job("shutdown / build (shutdown, macos)", "success")]
        ok, out = r.decide(self.CHOSEN, r.job_states(jobs))
        self.assertEqual([(t["app"], t["mac"]) for t in ok], [("awake", False), ("shutdown", True)])
        self.assertEqual([(t["app"], why) for t, why in out], [("check", "Windows build απέτυχε")])

    def test_mac_that_started_and_failed_keeps_the_tool_out(self):
        jobs = [job("awake / build (awake, linux)", "success"),
                job("awake / build (awake, windows)", "success"),
                job("awake / build (awake, macos)", "cancelled", 3)]
        ok, out = r.decide(self.CHOSEN[:1], r.job_states(jobs))
        self.assertEqual(ok, [])
        self.assertIn("macOS", out[0][1])

    def test_missing_jobs_count_as_failed(self):
        ok, out = r.decide(self.CHOSEN[:1], {})
        self.assertEqual(ok, [])
        self.assertEqual(out[0][1], "Linux και Windows build απέτυχε")

    def test_table(self):
        ok = [dict(self.CHOSEN[2], mac=True), dict(self.CHOSEN[0], mac=False)]
        text = r.decide_table(ok, [(self.CHOSEN[1], "Windows build απέτυχε")], True)
        self.assertIn("Περιμένει το Approve σου", text)
        self.assertIn("| Shutdown timer | 1.4.0 → 1.5.0 | Win ✓ Linux ✓ Mac ✓ |", text)
        self.assertIn("Mac αργότερα", text)
        self.assertIn("| File check 1.3.0 | Windows build απέτυχε |", text)
        self.assertIn("Dry run", r.decide_table(ok, [], False))

    def test_first_change(self):
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(os.path.join(d, "apps", "x"))
            with open(os.path.join(d, "apps", "x", "CHANGELOG.el.md"), "w", encoding="utf-8") as f:
                f.write("# Τι άλλαξε\n\n### 1.2.0 (2026-12-25)\n- **Νέο**: κάτι `καλό`.\n- άλλο\n\n### 1.1.0\n- παλιό\n")
            self.assertEqual(r.first_change("x", "1.2.0", d), "Νέο: κάτι καλό.")
            self.assertEqual(r.first_change("x", "1.1.0", d), "παλιό")
            self.assertEqual(r.first_change("x", "9.0.0", d), "")


class Files(unittest.TestCase):
    def test_tool_files_and_sums(self):
        with tempfile.TemporaryDirectory() as d:
            for o, name in (("linux", "Soffitta-Awake-1.3.2-linux-x86_64.AppImage"),
                            ("windows", "Soffitta-Awake-1.3.2-windows-x64.exe"),
                            ("macos", "Soffitta-Awake-1.3.2-macos-universal.zip")):
                os.makedirs(os.path.join(d, f"awake-{o}"))
                with open(os.path.join(d, f"awake-{o}", name), "w") as f:
                    f.write(o)
            os.makedirs(os.path.join(d, "awakex-linux"))
            open(os.path.join(d, "awakex-linux", "other.AppImage"), "w").close()
            files = r.tool_files(d, "awake")
            self.assertEqual(len(files), 3)
            sums = r.sums_text(files)
            self.assertIn("  Soffitta-Awake-1.3.2-windows-x64.exe\n", sums)
            self.assertEqual(len(sums.splitlines()), 3)


class CliFiles(unittest.TestCase):
    def setUp(self):
        self.calls = []
        self.saved = (r.gh, r.release_assets, r.tag_commit)
        r.gh = lambda *a, check=True: self.calls.append(a) or type("R", (), {"stdout": "", "returncode": 0})()
        r.release_assets, r.tag_commit = (lambda tag: None), (lambda tag: "")
        self.d = tempfile.mkdtemp()
        self.t = dict(r.CLI, version="1.0.0", tag="cli-v1.0.0")

    def tearDown(self):
        r.gh, r.release_assets, r.tag_commit = self.saved

    def put(self, o, name):
        os.makedirs(os.path.join(self.d, f"cli-{o}"), exist_ok=True)
        with open(os.path.join(self.d, f"cli-{o}", name), "w") as f:
            f.write(o)

    def test_cli_release_with_all_four(self):
        self.put("linux", "Soffitta-CLI-1.0.0-linux-x86_64.tar.gz")
        self.put("linux-arm64", "Soffitta-CLI-1.0.0-linux-arm64.tar.gz")
        self.put("windows", "Soffitta-CLI-1.0.0-windows-x64.zip")
        self.put("macos", "Soffitta-CLI-1.0.0-macos-universal.zip")
        self.assertEqual(len(r.tool_files(self.d, "cli", "cli")), 4)
        self.assertEqual(r.publish_one(self.t, self.d, "s" * 40, 1, os.path.join(self.d, "w")), "δημοσιεύτηκε")
        args = self.calls[0]
        self.assertEqual(args[:3], ("release", "create", "cli-v1.0.0"))
        notes = args[args.index("--notes") + 1]
        self.assertIn("soffitta", notes)
        self.assertIn(r.MARK, notes)
        self.assertEqual(args[args.index("--title") + 1], "Command line 1.0.0")

    def test_cli_without_arm64_is_refused(self):
        self.put("linux", "Soffitta-CLI-1.0.0-linux-x86_64.tar.gz")
        self.put("windows", "Soffitta-CLI-1.0.0-windows-x64.zip")
        with self.assertRaises(RuntimeError):
            r.publish_one(self.t, self.d, "s" * 40, 1, os.path.join(self.d, "w"))
        self.assertEqual(self.calls, [])


class MacLater(unittest.TestCase):
    def rel(self, tag, when="2026-12-24T10:00:00Z", assets=(), body="Portable builds.\n\n" + r.MARK + ": x"):
        return {"tag_name": tag, "published_at": when, "draft": False, "body": body,
                "assets": [{"name": a} for a in assets]}

    def test_finds_only_approved_releases_without_mac(self):
        rels = [self.rel("awake-v1.3.2"),
                self.rel("awake-v1.3.1", assets=["Soffitta-Awake-1.3.1-macos-universal.zip"]),
                self.rel("shutdown-v1.4.0", body="Portable builds."),  # not from an approved round
                self.rel("check-v1.3.0", assets=["Soffitta-Check-1.3.0-macos-universal.zip"]),
                self.rel("unknown-v1.0.0")]
        found = r.mac_find(TOOLS, rels, {}, NOW)
        self.assertEqual([t["tag"] for t in found], ["awake-v1.3.2"])
        self.assertEqual(found[0]["file"], "Awake")

    def test_only_newest_per_tool_recent_and_not_failing(self):
        rels = [self.rel("awake-v1.3.2", assets=["Soffitta-Awake-1.3.2-macos-universal.zip"]),
                self.rel("awake-v1.3.1"),  # older version: never
                self.rel("check-v1.3.0", when="2026-12-01T10:00:00Z"),  # too old
                self.rel("shutdown-v1.5.0")]
        self.assertEqual(r.mac_find(TOOLS, rels, {"shutdown-v1.5.0": 2}, NOW), [])
        self.assertEqual(len(r.mac_find(TOOLS, rels, {"shutdown-v1.5.0": 1}, NOW)), 1)

    def test_failures_counted_by_tag(self):
        fails = r.mac_failures([[job("shutdown-v1.5.0 / build (shutdown, macos) shutdown-v1.5.0", "failure")],
                                [job("shutdown-v1.5.0 / build (shutdown, macos) shutdown-v1.5.0", "cancelled")],
                                [job("check / build (check, macos)", "failure")]])
        self.assertEqual(fails, {"shutdown-v1.5.0": 1})

    def test_one_tag_by_hand(self):
        rels = [self.rel("shutdown-v1.4.0", when="2026-11-01T10:00:00Z", body="Portable builds."),
                self.rel("awake-v1.3.2")]
        found = r.mac_find(TOOLS, rels, {"shutdown-v1.4.0": 5}, NOW, only_tag="shutdown-v1.4.0")
        self.assertEqual([t["tag"] for t in found], ["shutdown-v1.4.0"])
        self.assertEqual(r.mac_find(TOOLS, rels, {}, NOW, only_tag="nope-v1.0.0"), [])

    def test_cli_release_gets_its_mac_file_too(self):
        tools = TOOLS + [dict(r.CLI)]
        found = r.mac_find(tools, [self.rel("cli-v1.0.0")], {}, NOW)
        self.assertEqual([(t["tag"], t["kind"]) for t in found], [("cli-v1.0.0", "cli")])
        fails = r.mac_failures([[job("cli-v1.0.0 / build (cli, macos) cli-v1.0.0", "failure")]])
        self.assertEqual(fails, {"cli-v1.0.0": 1})

    def test_mac_file_in_folder_or_flat(self):
        t = {"app": "pass", "file": "Password", "version": "1.4.0"}
        with tempfile.TemporaryDirectory() as d:
            open(os.path.join(d, "Soffitta-Password-1.4.0-macos-universal.zip"), "w").close()
            open(os.path.join(d, "Soffitta-Other-1.4.0-macos-universal.zip"), "w").close()
            self.assertEqual([os.path.basename(f) for f in r.mac_files(d, t)],
                             ["Soffitta-Password-1.4.0-macos-universal.zip"])
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(os.path.join(d, "pass-macos"))
            open(os.path.join(d, "pass-macos", "Soffitta-Password-1.4.0-macos-universal.zip"), "w").close()
            self.assertEqual(len(r.mac_files(d, t)), 1)

    def test_at_most_three(self):
        tools = [{"app": f"t{i}", "file": "T", "title": "T"} for i in range(5)]
        rels = [self.rel(f"t{i}-v1.0.0") for i in range(5)]
        self.assertEqual(len(r.mac_find(tools, rels, {}, NOW)), 3)


class Publish(unittest.TestCase):
    def setUp(self):
        self.calls = []
        self.saved = (r.gh, r.release_assets, r.tag_commit)
        r.gh = lambda *a, check=True: self.calls.append(a) or type("R", (), {"stdout": "", "returncode": 0})()
        self.d = tempfile.mkdtemp()
        for o, name in (("linux", "Soffitta-Awake-1.3.2-linux-x86_64.AppImage"),
                        ("windows", "Soffitta-Awake-1.3.2-windows-x64.exe")):
            os.makedirs(os.path.join(self.d, f"awake-{o}"))
            with open(os.path.join(self.d, f"awake-{o}", name), "w") as f:
                f.write(o)
        self.t = dict(TOOLS[0], version="1.3.2", tag="awake-v1.3.2")

    def tearDown(self):
        r.gh, r.release_assets, r.tag_commit = self.saved

    def test_new_release_without_mac(self):
        r.release_assets, r.tag_commit = (lambda tag: None), (lambda tag: "")
        msg = r.publish_one(self.t, self.d, "s" * 40, 1, os.path.join(self.d, "w"))
        self.assertIn("Mac", msg)
        args = self.calls[0]
        self.assertEqual(args[:3], ("release", "create", "awake-v1.3.2"))
        self.assertIn("--target", args)
        notes = args[args.index("--notes") + 1]
        self.assertIn(r.MARK, notes)
        self.assertIn("macOS file follows", notes)

    def test_existing_tag_is_never_overwritten(self):
        r.release_assets, r.tag_commit = (lambda tag: None), (lambda tag: "b" * 40)
        with self.assertRaises(RuntimeError):
            r.publish_one(self.t, self.d, "s" * 40, 1, os.path.join(self.d, "w"))
        r.release_assets, r.tag_commit = (lambda tag: []), (lambda tag: "s" * 40)
        with self.assertRaises(RuntimeError):  # first attempt: even at this commit
            r.publish_one(self.t, self.d, "s" * 40, 1, os.path.join(self.d, "w"))
        self.assertEqual(self.calls, [])

    def test_rerun_of_same_run_completes_its_own_release(self):
        have = ["Soffitta-Awake-1.3.2-linux-x86_64.AppImage", "Soffitta-Awake-1.3.2-windows-x64.exe"]
        r.release_assets, r.tag_commit = (lambda tag: have), (lambda tag: "s" * 40)
        self.assertIn("υπήρχε ήδη", r.publish_one(self.t, self.d, "s" * 40, 2, os.path.join(self.d, "w")))
        self.assertEqual(self.calls, [])

    def test_missing_windows_file_fails(self):
        import shutil
        shutil.rmtree(os.path.join(self.d, "awake-windows"))
        r.release_assets, r.tag_commit = (lambda tag: None), (lambda tag: "")
        with self.assertRaises(RuntimeError):
            r.publish_one(self.t, self.d, "s" * 40, 1, os.path.join(self.d, "w"))


if __name__ == "__main__":
    unittest.main()
