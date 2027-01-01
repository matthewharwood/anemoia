"""Offline checkpoint tests. No player saves, builds or Linear requests."""

import unittest
from copy import deepcopy
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import first_light
import review

PROBES = {
    "creative": "Compare two ring positions",
    "craft": "Inspect both focus outlines",
    "science": "Replay the same input sequence",
}


class ReviewTests(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        # Exercise personal-skill dispatch even on machines without Codex.
        self.calvin = self.root / "skills" / "calvin-game-designer"
        self.calvin.mkdir(parents=True)
        (self.calvin / "SKILL.md").write_text(
            "---\nname: calvin-game-designer\n---\nTest", encoding="utf-8"
        )
        installed = patch("roster.CALVIN_DIR", self.calvin)
        installed.start()
        self.addCleanup(installed.stop)
        review.method.cache_clear()
        self.addCleanup(review.method.cache_clear)
        self.source = self.root / "ui.rs"
        self.source.write_bytes(b"baseline")
        self.manifest = {
            "surface": "First Light",
            "inputs": ["ui.rs"],
            "states": {"gear": "Choose a ring", "pond": "Make a wish"},
        }
        self.s = review.begin(self.manifest, self.build())

    def build(self):
        return review.fingerprint(self.manifest, self.root)

    def send(self, kind, **details):
        # Mirror the CLI's commit on success, including failed validations.
        candidate = deepcopy(self.s)
        event = {
            "kind": kind,
            "role": self.s["role"],
            "round": self.s["round"],
        }
        if kind in review.SPECIALIST_EVENTS and self.s["role"] <= 30:
            event.update(review.header(self.s))
        event.update(details)
        review.record(candidate, event, self.manifest, self.build())
        self.s = candidate

    def inspect(self, **overrides):
        eligible = self.manifest["states"].keys() - review.held(self.s)
        checks = {k: f"trace/{self.s['role']}/{k}" for k in eligible}
        data = dict(
            research="Compare prompt and event log",
            counterexample="Quick device swap",
            checks=checks,
            gaps={},
            evaluation={
                "outcome": "frozen"
                if not eligible
                else "gap"
                if overrides.get("gaps")
                else "tested",
                "criterion": "Exact return to the selected item",
                "control": "Adjacent item deliberately gets focus",
                "challenge": "Move the item to a different page before Back",
                "result": "Correct item still selected",
                "evidence": "focus.csv",
                "next": "Check another wearer",
            },
            **PROBES,
        )
        self.send("review", **(data | overrides))

    def finish(self):
        for role in range(self.s["role"], 31):
            self.assertEqual(self.s["role"], role)
            self.inspect()
        return review.status(self.s, self.manifest, self.build())

    def goal(self, state="gear"):
        self.send(
            "goal",
            id="focus",
            states=[state],
            direction="up",
            baseline=2,
            expected=4,
            measure="Distinct successful focus returns",
            evidence="base.csv",
            **PROBES,
        )

    def test_unchanged_pass_requires_all_roles_in_order(self):
        with self.assertRaises(ValueError):
            self.inspect(role=2)
        with self.assertRaises(ValueError):
            self.inspect(checks={"gear": "trace"})
        self.assertEqual(self.finish()["action"], "Full unchanged pass")
        self.assertEqual([e["role"] for e in self.s["history"]], list(range(1, 31)))
        with self.assertRaises(ValueError):
            self.inspect()

    def brief(self):
        return review.brief(self.s, self.manifest, self.build())

    def player_note(self, **changes):
        example = dict(
            issue="ARE-100", project="P-ARE-11", states=["gear"],
            comment="https://linear.app/harwood/issue/ARE-100/gear#comment-1234abcd",
            category="preference", topic="button-focus", statement="Keep the outline.",
            readback="Player preference\n\nKeep the outline.\n\nPossible next test",
        )
        self.send("feedback", **(example | changes))

    def test_player_context_persists_without_answering_holds_or_crediting_a_role(self):
        self.send("hold", id="which", question="Which family?", states=["gear"],
                  evidence="gear.png", options=["A", "B"], recommendation="A")
        self.inspect()
        header = self.brief()["header"]
        self.player_note()
        brief = self.brief()
        self.assertEqual(brief["header"]["role"], 1)
        self.assertEqual(brief["frozen"], ["gear"])
        self.assertEqual(brief["decisions"], {})
        self.assertEqual(brief["player_feedback"][0]["statement"], "Keep the outline.")
        self.assertNotIn("readback", self.s["history"][-1])
        self.assertIsNone(self.s["pending"])
        self.assertNotEqual(brief["header"]["ticket"], header["ticket"])
        self.send("refresh", reason="Reconcile the review")
        self.assertEqual(brief["player_feedback"], self.brief()["player_feedback"])
        self.assertEqual(review.status(self.s, self.manifest, self.build())["player_feedback_count"], 1)

    def test_feedback_receipt_must_match_and_corrections_keep_original_history(self):
        self.player_note()
        first = review.feedback(self.s)[0]["comment"]
        second = first.replace("1234abcd", "fea76d45")
        for invalid in (
            {}, {"comment": first.replace("/gear", "/renamed")},
            {"comment": second, "issue": "ARE-101"},
            {"comment": second, "project": "P-ARE-12"},
            {"comment": second, "statement": "Build everything."},
            {"comment": second, "category": "approved"},
            {"comment": second, "states": ["unknown"]},
            {"comment": second, "topic": "price", "supersedes": first},
            {"comment": second.replace("/harwood/", "/other/")},
            {"comment": second.split("#")[0]},
        ):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                self.player_note(**invalid)
        self.player_note(comment=second, category="decision", supersedes=first,
                         statement="Use the fill.", readback="Player decision\nUse the fill.")
        self.assertEqual([x["statement"] for x in review.feedback(self.s)], ["Use the fill."])
        self.assertEqual(self.s["history"][0]["comment"], first)
        with self.assertRaises(ValueError):
            self.player_note(comment=second.replace("fea76d45", "b1234abc"), supersedes=first)

    def test_all_30_briefs_dispatch_distinct_readable_skills_in_order(self):
        sent = set()
        for n in range(1, 31):
            brief = self.brief()
            identity = brief["header"]
            self.assertEqual((identity["role"], identity["build"]), (n, self.build()))
            self.assertEqual(brief["eligible"], self.manifest["states"])
            self.assertNotIn(identity["skill"], sent)
            self.assertNotIn("history", brief)
            sent.add(identity["skill"])
            for name in brief["read"].values():
                self.assertTrue((review.ROOT / name).is_file())
            self.assertIn(identity["skill"], brief["read"]["skill"])
            self.inspect(**identity)
        self.assertEqual(len(sent), 30)
        with self.assertRaises(ValueError):
            self.brief()

    def test_game_design_brief_uses_calvin_between_onboarding_and_economy(self):
        for _ in range(5):
            self.inspect()
        self.assertEqual(self.brief()["header"]["skill"], "anemoia-onboarding-designer")
        self.inspect()
        b = self.brief()
        self.assertEqual(b["header"]["skill"], "calvin-game-designer")
        self.assertIsNone(b["missing_skill"])
        self.assertEqual(Path(b["read"]["skill"]), self.calvin / "SKILL.md")
        self.assertIn("anemoia-systems-designer", b["read"]["project"])
        with self.assertRaisesRegex(ValueError, "Stale"):
            self.inspect(skill="anemoia-systems-designer")
        self.inspect(**b["header"])
        self.assertEqual(self.brief()["header"]["skill"], "anemoia-economy-designer")

    def test_missing_calvin_allows_only_a_gap_then_continues_the_pass(self):
        (self.calvin / "SKILL.md").unlink()
        review.method.cache_clear()
        self.s = review.begin(self.manifest, self.build())
        for _ in range(6):
            self.inspect()
        b = self.brief()
        self.assertEqual(b["missing_skill"], "calvin-game-designer")
        self.assertNotIn("skill", b["read"])
        with self.assertRaisesRegex(ValueError, "Calvin is unavailable"):
            self.inspect()
        with self.assertRaisesRegex(ValueError, "Calvin is unavailable"):
            self.goal()
        self.send(
            "review",
            evaluation={"outcome": "gap"},
            checks={},
            gaps={name: "No Calvin installation" for name in b["eligible"]},
        )
        self.assertEqual(self.s["role"], 8)
        self.assertIn("Incomplete", self.finish()["action"])

    def test_checkpoint_and_hold_expire_an_earlier_ticket(self):
        initial = self.brief()["header"]
        self.send(
            "checkpoint",
            states=["pond"],
            finding="Wish completed",
            evidence="pond.csv",
            next="Interrupt pickup",
        )
        self.assertEqual(self.brief()["resume"]["next"], "Interrupt pickup")
        with self.assertRaisesRegex(ValueError, "Stale"):
            self.inspect(**initial)
        after = self.brief()["header"]
        self.send(
            "hold",
            id="pickup",
            question="Auto collect?",
            states=["pond"],
            options="Manual or automatic",
            recommendation="Manual",
            evidence="clip",
        )
        self.assertIsNone(self.brief()["resume"])
        self.assertEqual(self.brief()["frozen"], ["pond"])
        self.assertEqual(list(self.brief()["eligible"]), ["gear"])
        for update in [
            after,
            {"skill": "anemoia-ux-designer"},
            {"build": "wrong"},
            {"ticket": ""},
        ]:
            with (
                self.subTest(update=update),
                self.assertRaisesRegex(ValueError, "Stale"),
            ):
                self.inspect(**update)
        self.inspect()
        self.assertEqual(self.brief()["header"]["role"], 2)

    def test_evaluation_is_mandatory_and_must_acknowledge_gaps(self):
        for ev in [None, {}, {"outcome": "tested"}, {"outcome": "frozen"}]:
            with self.assertRaises(ValueError):
                self.inspect(evaluation=ev)
        self.inspect()
        ev = self.s["history"][-1]["evaluation"]
        with self.assertRaisesRegex(ValueError, "missing evidence"):
            self.inspect(
                evaluation=ev, checks={"gear": "tested"}, gaps={"pond": "no save"}
            )

    def test_legacy_seed_and_method_change_cannot_silently_reuse_signoff(self):
        del self.s["method"]
        self.assertEqual(self.brief()["header"]["role"], 1)
        self.inspect()
        self.goal()
        self.assertEqual(self.s["method"], review.method())
        with patch("review.method", return_value="new protocol"):
            status = review.status(self.s, self.manifest, self.build())
            self.assertTrue(status["method_changed"])
            self.assertEqual(status["current_method"], "new protocol")
            self.assertNotEqual(status["current_method"], status["method"])
            with self.assertRaisesRegex(ValueError, "method"):
                self.brief()
            with self.assertRaisesRegex(ValueError, "method"):
                self.inspect()
            self.send("refresh", reason="New adversarial controls")
            with self.assertRaisesRegex(ValueError, "protected"):
                self.brief()
            with self.assertRaisesRegex(ValueError, "protected"):
                self.inspect()
            self.send(
                "verify",
                results={"focus": {"value": 2, "safe": True, "evidence": "new.csv"}},
            )
            self.assertEqual(self.brief()["header"]["role"], 1)
            self.assertEqual(self.brief()["metrics"]["focus"]["floor"], 2)

    def test_no_invented_work_when_all_frozen(self):
        self.send(
            "hold",
            id="intent",
            question="Intent?",
            states=["gear", "pond"],
            options="One or both",
            recommendation="Both",
            evidence="clip",
        )
        self.assertFalse(self.brief()["eligible"])
        self.send("review", evaluation={"outcome": "frozen"}, checks={}, gaps={})
        self.assertEqual(self.s["role"], 2)

    def test_gaps_prevent_signoff(self):
        self.inspect(checks={"gear": "observed"}, gaps={"pond": "No pad"})
        result = self.finish()
        self.assertEqual(result["gaps"]["1"], {"pond": "No pad"})
        self.assertIn("Incomplete", result["action"])

    def test_freeze_collect_questions_and_resume_after_one_reply(self):
        for key in ("payment", "pickup"):
            self.send(
                "hold",
                id=key,
                states=["pond"],
                question=f"When should {key} happen?",
                evidence="pond.png",
                options="At launch or on return",
                recommendation="On return",
            )
        answers = {"payment": "At launch", "pickup": "On return"}
        with self.assertRaises(ValueError):
            review.form(self.s)
        with self.assertRaises(ValueError):
            self.send("answers", answers=answers)
        with self.assertRaises(ValueError):
            self.goal("pond")
        with self.assertRaises(ValueError):
            self.inspect(checks={"gear": "trace", "pond": "frozen"})
        self.assertEqual(self.finish()["frozen"], ["pond"])
        path = self.root / "ledger.json"
        review.save(path, self.s)
        self.s = review.load(path)
        form = review.form(self.s)
        for key in answers:
            self.assertIn(f"When should {key} happen?", form)
        with self.assertRaises(ValueError):
            self.send("answers", answers={"payment": "At launch"})
        self.send("answers", answers={"payment": "At launch", "pickup": None})
        self.assertEqual(set(self.s["questions"]), {"pickup"})
        self.assertEqual(review.held(self.s), {"pond"})
        self.s = review.load(path)
        self.send("answers", answers=answers)
        self.assertEqual(self.brief()["decisions"]["payment"]["answer"], "At launch")
        self.assertEqual(
            (self.s["round"], self.s["role"], review.held(self.s)), (2, 1, set())
        )
        self.inspect()
        self.assertEqual(self.s["history"][-1]["checks"].keys(), {"gear", "pond"})

    def test_frozen_metric_and_removed_state(self):
        self.goal()
        self.send(
            "hold",
            id="slot",
            states=["gear"],
            question="Which slot is active?",
            evidence="gear.png",
            options="Left or right",
            recommendation="Left",
        )
        self.send("refresh", reason="External revision")
        self.send(
            "verify",
            results={"focus": {"value": 10, "safe": True, "evidence": "trace.csv"}},
        )
        self.assertEqual(self.s["goals"]["focus"]["floor"], 2)
        self.manifest = self.manifest | {"states": {"gear": "Choose a ring"}}
        with self.assertRaises(ValueError):
            self.send("refresh", reason="Removed pond")

    def test_decision_form_accepts_choices_with_consequences(self):
        hold = {
            "id": "pickup",
            "question": "Who collects?",
            "recommendation": "Manual",
            "states": ["pond"],
            "evidence": "pond.png",
        }
        for invalid in [[], ["One"], ["Yes", " yes "], ["One", ""], ["A", 2]]:
            with self.assertRaises(ValueError):
                self.send("hold", options=invalid, **hold)
        self.send(
            "hold", options=["Manual keeps the pause", "Auto skips the return"], **hold
        )
        self.finish()
        self.assertIn(
            "- Manual keeps the pause\n- Auto skips the return", review.form(self.s)
        )

    def test_source_drift_change_receipt_and_floor_survive_refresh(self):
        self.inspect()
        self.goal()
        self.send(
            "trial",
            id="focus",
            approach="Restore by action",
            value=40,
            safe=True,
            evidence="candidate.csv",
        )
        self.source.write_bytes(b"new focus behavior")
        with self.assertRaises(ValueError):
            self.inspect()
        change = {
            "states": ["gear"],
            "goal": "focus",
            "before": "Row index",
            "after": "Action identity",
            "why": "Restore focus after sorting",
            "checks": "40 returns",
            "evidence": "frames",
            "results": {
                "focus": {"value": 40, "safe": True, "evidence": "release.csv"}
            },
        }
        with self.assertRaises(ValueError):
            self.send(
                "change", target="https://linear.app/harwood/issue/XYZ-20", **change
            )
        self.send("change", target=review.PROJECT, **change)
        self.assertEqual((self.s["round"], self.s["role"]), (2, 1))
        pending = self.s["pending"]
        self.assertIn(pending["marker"], pending["body"])
        with self.assertRaises(ValueError):
            self.inspect()
        with self.assertRaises(ValueError):
            self.send("receipt", comment_id="fixture", marker="wrong")
        self.send("receipt", comment_id="fixture", marker=pending["marker"])
        self.inspect()
        self.source.write_bytes(b"second revision")
        self.send("refresh", reason="External revision")
        self.assertEqual((self.s["round"], self.s["role"]), (3, 1))
        self.assertEqual(self.s["goals"]["focus"]["floor"], 40)
        self.assertFalse(self.s["measured"])
        with self.assertRaises(ValueError):
            self.send(
                "verify",
                results={
                    "focus": {"value": 39, "safe": True, "evidence": "regression.csv"}
                },
            )
        with self.assertRaisesRegex(ValueError, "fresh evidence"):
            self.send("verify", results=change["results"])
        self.send(
            "verify",
            results={"focus": {"value": 40, "safe": True, "evidence": "new-build.csv"}},
        )
        self.assertTrue(self.s["measured"])
        with self.assertRaises(ValueError):
            self.send("verify", results=change["results"])

    def test_first_light_discovery_and_grouped_boundaries(self):
        source = self.root / "prototypes/first-light/src/desktop.rs"
        source.parent.mkdir(parents=True)
        source.write_text(
            """// enum Panel { Ignore }
            pub enum Panel { #[default] World, Gear(Person), /* old */ WindowRoads,
                             NewView { pos: (u8, u8), id: u64 } }""",
            encoding="utf-8",
        )
        seed = first_light.inventory(self.root)
        self.assertEqual(
            {k for k in seed["states"] if k.startswith("panel-")},
            {"panel-world", "panel-gear", "panel-window-roads", "panel-new-view"},
        )
        self.assertIn("boundary-hardware", seed["states"])
        self.assertIn("prototypes/first-light/content", seed["inputs"])

    def test_late_change_resets_29_reviews_preserves_floor_and_blocks_stale_workers(
        self,
    ):
        for _ in range(29):
            self.inspect()
        self.assertEqual(self.brief()["header"]["skill"], "anemoia-qa-lead")
        old = self.brief()["header"]
        self.goal()
        self.send(
            "trial",
            id="focus",
            approach="stable IDs",
            value=40,
            safe=True,
            evidence="rows",
        )
        self.send(
            "trial",
            id="focus",
            approach="restore on sort",
            value=200,
            safe=True,
            evidence="sort",
        )
        self.send(
            "trial",
            id="focus",
            approach="reuse targets",
            value=400,
            safe=False,
            evidence="reused",
        )
        proof = {
            "id": "focus",
            "proof": "exhaustive",
            "confirmed": True,
            "constraint": "200 distinct paths",
            "alternatives": "Restore at entry or after sort",
            "evidence": "path census",
            "independent_check": "Reverse census matches",
        }
        self.send(
            "bracket", excluded=201, resolution=1, order="Nested path sets", **proof
        )
        self.send("limit", bound=200, next_stricter="201 duplicates a path", **proof)
        current = self.brief()["header"]
        self.source.write_bytes(b"fixture, changed at the very last role")
        data = {
            "states": ["gear"],
            "goal": "focus",
            "target": review.PROJECT,
            "before": "selection lost",
            "after": "restored",
            "why": "identity preserved",
            "checks": "fresh replay",
            "evidence": "fixture",
            "results": {
                "focus": {"value": 200, "safe": True, "evidence": "release replay"}
            },
        }
        with self.assertRaisesRegex(ValueError, "Stale"):
            self.send("change", **old, **data)
        self.send("change", **current, **data)
        self.assertIn("QA Lead", self.s["pending"]["body"])
        self.assertEqual(self.s["round"], 2)
        with self.assertRaisesRegex(ValueError, "receipt"):
            self.brief()
        self.send("receipt", comment_id="simulated", marker=self.s["pending"]["marker"])
        self.assertEqual(self.brief()["header"]["skill"], "anemoia-game-director")
        self.assertEqual(self.brief()["metrics"]["focus"]["floor"], 200)
        self.assertEqual(self.brief()["metrics"]["focus"]["ambition"], 400)
        with self.assertRaisesRegex(ValueError, "Stale"):
            self.inspect(**current)
        self.assertEqual(self.finish()["action"], "Full unchanged pass")


if __name__ == "__main__":
    unittest.main()
