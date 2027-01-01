"""Run with python -B test_goals.py from the skill's scripts directory."""

import unittest

import goals


def metric(direction="up", baseline=2, expected=10):
    return goals.create(
        {
            "direction": direction,
            "baseline": baseline,
            "expected": expected,
            "states": ["gear"],
            "measure": "Rows laid out per frame"
            if direction == "up"
            else "Layout time in ms",
            "creative": "Keep the item silhouettes",
            "craft": "Keep prompt and quantity distinct",
            "science": "Use the same inventory, scale and input trace",
            "evidence": "baseline.csv",
        }
    )


def trial(g, value, approach, safe=True):
    goals.attempt(
        g,
        {
            "aim": g["target"],
            "value": value,
            "approach": approach,
            "safe": safe,
            "evidence": f"{approach}.csv",
        },
    )


def constraint(bound, **overrides):
    record = {
        "bound": bound,
        "proof": "measured-bound",
        "confirmed": True,
        "constraint": "Further gains lose focus feedback",
        "alternatives": "Tried batching and reflow",
        "evidence": "comparison.csv",
        "independent_check": "Repeated on another device",
        "next_stricter": "The next step violates the fixed guardrail",
    }
    return record | overrides


def result(value):
    return {"value": value, "safe": True, "evidence": "integrated.csv"}


class TenfoldGoals(unittest.TestCase):
    def test_unsafe_evidence_cannot_raise_the_floor_or_prove_a_limit(self):
        g = metric(baseline=10)
        trial(g, 50, "two columns")
        trial(g, 100, "clipped", safe=False)
        for row in (
            result(100) | {"safe": False},
            result(100) | {"evidence": "clipped.csv"},
        ):
            with self.assertRaises(ValueError):
                goals.verify({"rate": g}, {"rate": row})
        for claim in (
            constraint(50, confirmed=False),
            constraint(50, proof="unavailable"),
        ):
            with self.assertRaises(ValueError):
                goals.limit(g, claim)
        self.assertEqual((g["best"], g["floor"], g["target"]), (50, 10, 100))

    def test_stretch_then_protect_best_safe_frontier(self):
        g = metric(baseline=10)
        self.assertEqual(g["target"], 100)
        trial(g, 100, "preload")
        self.assertEqual(g["target"], 1000)
        trial(g, 500, "batching")
        trial(g, 1200, "reflow", safe=False)
        self.assertEqual((g["best"], g["target"], g["floor"]), (500, 1000, 10))
        goals.limit(g, constraint(500))
        self.assertTrue(g["limited"])
        self.assertEqual(g["target"], 500)
        self.assertEqual((g["expected"], g["ambition"]), (10, 1000))

        tracked = {"rate": g}
        with self.assertRaises(ValueError):
            goals.verify(tracked, {"rate": result(499)}, promoting="rate")
        goals.verify(tracked, {"rate": result(500)}, promoting="rate")
        with self.assertRaisesRegex(ValueError, "fresh evidence"):
            goals.verify(tracked, {"rate": result(500)})
        goals.verify(tracked, {"rate": result(500) | {"evidence": "recheck.csv"}})
        with self.assertRaises(ValueError):
            goals.verify(tracked, {"rate": result(499)})
        self.assertEqual(g["floor"], 500)
        self.assertEqual(g["floor"] / g["baseline"], 50)

    def test_lower_is_better_and_zero_is_terminal(self):
        g = metric("down", baseline=40)
        self.assertEqual(g["target"], 1)
        trial(g, 1, "pooling")
        self.assertEqual(g["target"], 0.1)
        trial(g, 0.5, "caching")
        trial(g, 0.2, "skipping", safe=False)
        goals.limit(g, constraint(0.5))
        goals.verify({"time": g}, {"time": result(0.5)}, promoting="time")
        with self.assertRaises(ValueError):
            goals.verify({"time": g}, {"time": result(0.51)})
        with self.assertRaisesRegex(ValueError, "Reopen"):
            trial(g, 0, "remove redundant pass")
        goals.advance(
            g, {"kind": "reopen", "reason": "New backend", "evidence": "comparison.csv"}
        )
        trial(g, 0, "remove redundant pass")
        self.assertTrue(g["limited"])
        self.assertEqual((g["best"], g["target"], g["floor"]), (0, 0, 0.5))

    def test_every_integer_bound_between_milestones_in_both_directions(self):
        # The fixture's feasibility predicate is exact and monotonic. An ordinary
        # failed experiment would not justify excluding more ambitious probes.
        for direction, start, blocked, bounds in (
            ("up", 100, 1000, range(100, 1000)),
            ("down", 1000, 100, range(101, 1001)),
        ):
            for boundary in bounds:
                base = 10 if direction == "up" else 10000
                g = metric(direction, baseline=base, expected=base)
                trial(g, start, "first milestone")
                trial(g, start, "alternative A")
                trial(g, start, "alternative B")
                edge = constraint(
                    boundary,
                    order="Fixed nested finite sets",
                    resolution=1,
                    excluded=blocked,
                )
                goals.bracket(g, edge)
                seen = set()
                while (point := goals.probe(g)) is not None:
                    self.assertNotIn(point, seen)
                    seen.add(point)
                    if goals.better(g, point, boundary):
                        goals.bracket(g, edge | {"excluded": point})
                    else:
                        trial(g, point, f"tested {point}")
                self.assertEqual(g["best"], boundary)
                self.assertFalse(g["limited"])
                goals.limit(g, constraint(boundary))
                goals.verify({"m": g}, {"m": result(boundary)}, promoting="m")
                self.assertEqual((g["floor"], g["ambition"]), (boundary, blocked))

    def test_stronger_baseline_and_overshoot_raise_ambition(self):
        g = metric(baseline=20)
        self.assertEqual(g["target"], 200)
        trial(g, 300, "new layout")
        self.assertEqual(g["target"], 3000)
        self.assertEqual(metric("down", baseline=5)["target"], 0.5)

    def test_decimal_milestones_and_no_reuse_of_measurements(self):
        g = metric("up", baseline=0.07, expected=0.07)
        self.assertEqual(g["target"], 0.7)
        trial(g, 0.7, "first")
        self.assertEqual(g["target"], 7)
        with self.assertRaisesRegex(ValueError, "distinct evidence"):
            trial(g, 2, "first")
        goals.verify({"g": g}, {"g": result(0.7)}, promoting="g")
        trial(g, 2, "second")
        with self.assertRaisesRegex(ValueError, "Independently"):
            goals.verify({"g": g}, {"g": result(2)}, promoting="g")
        self.assertEqual(metric("down", baseline=0.29)["target"], 0.029)

    def test_gap_search_in_both_directions_and_disproof(self):
        g = metric(baseline=10)
        trial(g, 100, "warm")
        trial(g, 500, "batch")
        trial(g, 300, "redraw")
        self.assertEqual(goals.probe(g), 1000)
        edge = constraint(
            500, excluded=1000, resolution=1, order="Every row needs a unique slot"
        )
        for override in [
            {"confirmed": False},
            {"excluded": 500},
            {"excluded": 1001},
            {"order": ""},
            {"resolution": 0},
        ]:
            with self.assertRaises(ValueError):
                goals.bracket(g, edge | override)
        goals.bracket(g, edge)
        self.assertEqual(goals.probe(g), 750)
        trial(g, 750, "clip", safe=False)
        self.assertEqual(goals.probe(g), 750)
        goals.bracket(g, edge | {"excluded": 750})
        self.assertEqual(goals.probe(g), 625)
        self.assertEqual(g["ambition"], 1000)
        goals.bracket(g, edge | {"excluded": 501})
        self.assertIsNone(goals.probe(g))
        self.assertFalse(g["limited"])
        trial(g, 510, "new representation")
        self.assertIsNone(g["bracket"])
        self.assertEqual(goals.probe(g), 1000)
        g = metric("down", baseline=40)
        trial(g, 1, "pool")
        trial(g, 0.5, "cache")
        trial(g, 0.2, "bad", safe=False)
        goals.bracket(g, edge | {"excluded": 0.1, "resolution": 0.01})
        self.assertEqual(goals.probe(g), 0.3)
        trial(g, 0.3, "better")
        self.assertEqual(goals.probe(g), 0.2)
        with self.assertRaisesRegex(ValueError, "open interval"):
            goals.limit(g, constraint(0.3))
        goals.bracket(g, edge | {"excluded": 0.29, "resolution": 0.01})
        goals.limit(g, constraint(0.3))
        self.assertIsNone(goals.probe(g))
        with self.assertRaisesRegex(ValueError, "Independently"):
            goals.verify(
                {"rate": g},
                {"rate": result(0.3) | {"evidence": "better.csv"}},
                promoting="rate",
            )

    def test_misses_must_be_distinct_current_and_backed_by_evidence(self):
        g = metric()
        trial(g, 50, "previous target")
        trial(g, 100, "preload")
        trial(g, 500, "batching")
        trial(g, 400, " BATCHING ")
        with self.assertRaises(ValueError):
            goals.limit(g, constraint(500))
        trial(g, 300, "reflow")
        for invalid in (
            constraint(300),
            constraint(500, independent_check=" "),
            constraint(500, alternatives=""),
            constraint(500, next_stricter=""),
            constraint(500, evidence=""),
        ):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                goals.limit(g, invalid)
        self.assertFalse(g["limited"])
        self.assertEqual(g["target"], 1000)

    def test_missing_measurements_and_cross_metric_regressions_block_promotion(self):
        tracked = {"time": metric("down", baseline=40), "rate": metric()}
        results = {"time": result(30), "rate": result(100)}
        for key in ("missing", "rate"):
            with self.assertRaises(ValueError):
                goals.verify(tracked, results, promoting=key)
        with self.assertRaises(ValueError):
            goals.verify(tracked, results | {"rate": result(1)})
        self.assertEqual(tracked["time"]["floor"], 40)
        trial(tracked["rate"], 100, "preload")
        for results in (
            {"rate": result(100)},
            {"rate": result(100), "time": result(41)},
            {"rate": result(100), "time": {"value": 30, "evidence": ""}},
        ):
            with self.subTest(results=results), self.assertRaises(ValueError):
                goals.verify(tracked, results, promoting="rate")
        goals.verify(
            tracked,
            {"time": result(30) | {"replication": "second.csv"}, "rate": result(100)},
            promoting="rate",
        )
        self.assertEqual(tracked["time"]["floor"], 30)
        self.assertEqual(tracked["rate"]["floor"], 100)

    def test_reject_invalid_measurements_and_missing_guardrails(self):
        g = metric()
        for value in (-1, True, float("nan"), float("inf"), "500"):
            with self.subTest(value=value), self.assertRaises(ValueError):
                trial(g, value, "invalid")
        with self.assertRaises(ValueError):
            trial(g, 500, "unchecked", safe="yes")
        self.assertEqual(g["attempts"], [])
        with self.assertRaises(ValueError):
            metric(expected=0)
        with self.assertRaises(ValueError):
            metric("down", baseline=0)


if __name__ == "__main__":
    unittest.main()
