"""Exercise the same private journal for every standalone role, without game data."""

import json
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

from challenge import journal, replay
from roster import ROLES

GOAL = {
    "kind": "goal",
    "id": "coverage",
    "skill": ROLES[0][2],
    "states": ["control", "mutant"],
    "measure": "Distinct paired input contexts",
    "baseline": 10,
    "expected": 10,
    "direction": "up",
    "creative": "Recognizable interaction",
    "craft": "No false alarms",
    "science": "Reserved cases, constant decision rule",
    "evidence": "initial",
}
PROOF = {
    "proof": "exhaustive",
    "constraint": "Five callers times 100 reachable states",
    "alternatives": "Crossed navigation and interruption orders",
    "confirmed": True,
    "independent_check": "Second enumerator agrees",
    "evidence": "enumeration",
}


def run(*events):
    return replay(json.dumps(e) for e in events)


def trial(value, approach, safe=True):
    return {
        "kind": "trial",
        "id": "coverage",
        "approach": approach,
        "value": value,
        "safe": safe,
        "evidence": f"trial-{approach}",
    }


def protect(value, evidence="fresh"):
    return {
        "kind": "protect",
        "id": "coverage",
        "holdout": "independent replay",
        "results": {"coverage": {"value": value, "safe": True, "evidence": evidence}},
    }


class Journal(unittest.TestCase):
    def test_calvin_and_prior_project_studies_both_replay(self):
        for name in ("anemoia-systems-designer", "calvin-game-designer"):
            restored = run(GOAL | {"skill": name}, trial(100, "payoffs"), protect(100))
            self.assertEqual(restored["skill"], name)
            self.assertEqual(restored["metrics"]["coverage"]["floor"], 100)

    def test_rejected_event_reports_the_exact_proposed_line(self):
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / "study.jsonl"
            event = Path(tmp) / "event.json"
            event.write_text(json.dumps(GOAL | {"kind": "invalid"}), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "Journal line 1:"):
                journal(path, event)
            self.assertFalse(path.exists())
            for suffix in (b"", b"\n", b"\r\n", b"\r"):
                with self.subTest(suffix=suffix):
                    before = json.dumps(GOAL).encode() + suffix
                    path.write_bytes(before)
                    with self.assertRaisesRegex(ValueError, "Journal line 2:"):
                        journal(path, event)
                    self.assertEqual(path.read_bytes(), before)

    def test_verify_cannot_promote_a_partial_result(self):
        result = run(GOAL, trial(100, "safe"), protect(60) | {"kind": "verify"})
        m = result["metrics"]["coverage"]
        self.assertEqual((m["floor"], m["best"]), (10, 100))
        self.assertEqual(result["open"], ["coverage"])

    def test_record_rejects_without_poisoning_and_bridges_a_revised_method(self):
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / "solo/study.jsonl"
            event = Path(tmp) / "event.json"

            def send(row):
                event.write_text(json.dumps(row, indent=2), encoding="utf-8-sig")
                return journal(path, event)

            with self.assertRaises(ValueError):
                send(GOAL | {"skill": "not registered"})
            self.assertFalse(path.exists())
            self.assertFalse(send(GOAL)["needs_comparison"])
            send(trial(100, "pass"))
            self.assertEqual(send(protect(100))["metrics"]["coverage"]["floor"], 100)
            accepted = path.read_bytes()
            with self.assertRaisesRegex(ValueError, "Regression"):
                send(protect(99) | {"kind": "verify"})
            with self.assertRaisesRegex(ValueError, "fresh evidence"):
                send(protect(100) | {"kind": "verify"})
            self.assertEqual(accepted, path.read_bytes())
            self.assertEqual(
                json.loads(event.read_text(encoding="utf-8-sig"))["kind"], "verify"
            )
            send(trial(500, "next"))
            with patch("challenge.specialist_digest", return_value="changed"):
                self.assertTrue(journal(path)["needs_comparison"])
                with self.assertRaisesRegex(ValueError, "Recheck"):
                    send(protect(500, "fresh-case"))
                with self.assertRaisesRegex(ValueError, "bridge"):
                    send(protect(100, "old and new") | {"kind": "verify"})
                stamp = send(
                    protect(100, "old and new")
                    | {
                        "kind": "verify",
                        "bridge": "reran same hidden set on both versions",
                    }
                )
                self.assertFalse(stamp["needs_comparison"])
                self.assertEqual(stamp["metrics"]["coverage"]["floor"], 100)
                self.assertEqual(
                    send(protect(500, "fresh-case"))["metrics"]["coverage"]["floor"],
                    500,
                )

    def test_every_skill_uses_the_same_contract(self):
        for _, _, skill in ROLES:
            with self.subTest(skill=skill):
                start = run(GOAL | {"skill": skill})
                self.assertEqual(start["skill"], skill)
                self.assertEqual(start["metrics"]["coverage"]["next_probe"], 100)
                self.assertEqual(start["open"], ["coverage"])
                case = [
                    GOAL | {"skill": skill},
                    trial(100, "first"),
                    protect(100, "held-out"),
                    trial(500, "second"),
                    trial(1000, "repeated", safe=False),
                ]
                self.assertEqual(run(*case)["metrics"]["coverage"]["next_probe"], 1000)
                case += [
                    PROOF
                    | {
                        "kind": "limit",
                        "id": "coverage",
                        "bound": 500,
                        "next_stricter": "501 repeats an existing group",
                    },
                    protect(500),
                ]
                self.assertFalse(run(*case)["open"])
                with self.assertRaisesRegex(ValueError, "Regression"):
                    run(*case, protect(499, "check") | {"kind": "verify"})

    def test_ten_to_five_hundred_is_a_floor_only_after_fresh_proof(self):
        case = [
            GOAL,
            trial(100, "enumerate"),
            protect(100, "release-a"),
            trial(400, "full sample"),
            trial(300, "sweep"),
        ]
        edge = PROOF | {
            "kind": "bracket",
            "id": "coverage",
            "order": "Unique reachable states",
            "resolution": 1,
            "excluded": 501,
        }
        case.append(edge)
        self.assertEqual(run(*case)["metrics"]["coverage"]["next_probe"], 450)
        case += [trial(450, "alternate"), trial(500, "all")]
        self.assertEqual(run(*case)["metrics"]["coverage"]["floor"], 100)
        self.assertIsNone(run(*case)["metrics"]["coverage"]["next_probe"])
        case.append(
            PROOF
            | {
                "kind": "limit",
                "id": "coverage",
                "bound": 500,
                "next_stricter": "501 reuses a caller/state pair",
            }
        )
        self.assertEqual(run(*case)["open"], ["coverage"])
        for last in [
            protect(499),
            protect(500, "trial-all"),
            protect(500) | {"holdout": ""},
        ]:
            with self.assertRaises(ValueError):
                run(*case, last)
        case.append(protect(500))
        result = run(*case)
        self.assertFalse(result["open"])
        m = result["metrics"]["coverage"]
        self.assertEqual(
            (m["expected"], m["ambition"], m["best"], m["floor"]), (10, 1000, 500, 500)
        )
        run(*case, protect(500, "again") | {"kind": "verify"})
        with self.assertRaisesRegex(ValueError, "Regression"):
            run(*case, protect(499, "regressed") | {"kind": "verify"})
        case.append(
            {
                "kind": "reopen",
                "id": "coverage",
                "reason": "Added caller",
                "evidence": "new route",
            }
        )
        m = run(*case)["metrics"]["coverage"]
        self.assertEqual((m["floor"], m["next_probe"]), (500, 5000))

    def test_no_cross_role_replay_or_implicit_protection(self):
        for events in [
            [],
            [GOAL | {"skill": "anemoia-ui-research"}],
            [GOAL, GOAL],
            [GOAL, trial(100, "safe") | {"skill": ROLES[-1][2]}],
            [GOAL, trial(100, "unsafe", False), protect(100)],
            [GOAL, protect(100)],
            [GOAL, {"kind": "other", "id": "coverage"}],
            [GOAL, GOAL | {"id": "other"}, trial(100, "safe"), protect(100)],
        ]:
            with self.subTest(events=len(events)), self.assertRaises(ValueError):
                run(*events)
        with self.assertRaisesRegex(ValueError, "line 2"):
            replay([json.dumps(GOAL), "{"])


if __name__ == "__main__":
    unittest.main()
