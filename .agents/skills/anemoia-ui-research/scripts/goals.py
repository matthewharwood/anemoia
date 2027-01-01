"""Tenfold targets for comparable measurements. Only integrated results set floors."""

import math
from decimal import Decimal


def require(ok, message):
    if not ok:
        raise ValueError(message)


def fields(data, *keys):
    require(isinstance(data, dict), "Expected a JSON object")
    for key in keys:
        require(
            isinstance(data.get(key), str) and data[key].strip(),
            f"Missing text for {key}",
        )


def number(value):
    require(
        type(value) in (float, int) and math.isfinite(value) and value >= 0,
        "Measurements must be finite, nonnegative numbers",
    )
    return value


def better(g, a, b):
    return a > b if g["direction"] == "up" else a < b


def stretch(g, value):
    # Shift the decimal point, avoiding binary drift such as 0.07 * 10 > 0.7.
    if g["direction"] == "up" and isinstance(value, int):
        target = value * 10
    else:
        target = float(Decimal(str(value)).scaleb(1 if g["direction"] == "up" else -1))
    require(
        number(target) > 0 and target != value or value == 0,
        "Use a different measurement scale",
    )
    g.update(
        target=target, ambition=target, limited=value == 0, attempts=[], bracket=None
    )


def create(e):
    fields(e, "measure", "direction", "creative", "craft", "science", "evidence")
    require(e["direction"] in ("up", "down"), "Choose up or down")
    base, expected = number(e["baseline"]), number(e["expected"])
    require(expected > 0, "Choose a positive expected value for a tenfold goal")
    states = e["states"]
    require(
        isinstance(states, list)
        and states
        and all(isinstance(x, str) and x.strip() for x in states)
        and len(set(states)) == len(states),
        "Use distinct, named cases for the measurement",
    )
    g = {
        "direction": e["direction"],
        "measure": e["measure"],
        "states": e["states"],
        "baseline": base,
        "expected": expected,
        "floor": base,
        "best": base,
        "guardrails": {k: e[k] for k in ("creative", "craft", "science")},
        "candidate_evidence": [e["evidence"]],
        "unsafe_evidence": [],
        "attempts": [],
    }
    anchor = base if better(g, base, expected) else expected
    stretch(g, anchor)
    require(not g["limited"], "Already at zero. Use another meaningful test")
    return g


def attempt(g, e):
    require(not g["limited"], "Reopen a proven bound before another experiment")
    fields(e, "approach", "evidence")
    require(type(e.get("safe")) is bool, "Record whether all guardrails held")
    value = number(e["value"])
    require(
        e["evidence"] not in g.get("candidate_evidence", []) + g["unsafe_evidence"],
        "Use a distinct evidence reference for each trial",
    )
    if not e["safe"]:
        g["unsafe_evidence"].append(e["evidence"])
    else:
        g.setdefault("candidate_evidence", []).append(e["evidence"])
    g["attempts"].append(
        {
            "approach": e["approach"],
            "aim": g["target"],
            "safe": e["safe"],
            "value": value,
            "evidence": e["evidence"],
        }
    )
    if e["safe"] and better(g, value, g["best"]):
        g["best"] = value
        discard_disproved_bracket(g)
        if not better(g, g["target"], value):
            stretch(g, value)


def discard_disproved_bracket(g):
    bracket = g.get("bracket")
    if bracket and not better(g, bracket["excluded"], g["best"]):
        g["bracket"] = None


def substantiate(g, e):
    """A number of misses alone can never establish a ceiling."""
    fields(e, "constraint", "alternatives", "evidence", "independent_check")
    require(
        e.get("proof") in ("contradiction", "measured-bound", "exhaustive"),
        "Document a provable limit, not just failed attempts",
    )
    require(
        e.get("confirmed") is True, "Independent validation of the limit is missing"
    )
    require(not g["limited"], "Already holding the frontier")
    misses = {
        t["approach"].strip().casefold()
        for t in g["attempts"]
        if t["aim"] == g["target"]
        and (not t["safe"] or better(g, g["target"], t["value"]))
    }
    require(len(misses) >= 2, "Explore distinct approaches at the current target first")


def bracket(g, e):
    """Narrow an ordered search only from a documented, challenged exclusion."""
    substantiate(g, e)
    fields(e, "order")
    excluded, step = number(e["excluded"]), number(e["resolution"])
    previous = g.get("bracket")
    require(step > 0, "Measurement resolution must be positive")
    require(
        better(g, excluded, g["best"]) and not better(g, excluded, g["target"]),
        "Prove exclusion strictly beyond the best, up to the target",
    )
    if previous:
        require(
            previous["resolution"] == step
            and better(g, previous["excluded"], excluded),
            "Preserve resolution and tighten the exclusion",
        )
    g["bracket"] = {"excluded": excluded, "resolution": step}


def probe(g):
    if g["limited"]:
        return None
    edge = g.get("bracket")
    if not edge:
        return g["target"]
    best, excluded, step = (
        Decimal(str(x)) for x in (g["best"], edge["excluded"], edge["resolution"])
    )
    distance = abs(excluded - best)
    if distance <= step:
        return None  # No representable point inside. A limit still requires proof.
    offset = max(1, int(distance / (2 * step))) * step
    point = best + offset if excluded > best else best - offset
    result = int(point) if point == int(point) else float(point)
    require(
        better(g, result, g["best"]) and better(g, edge["excluded"], result),
        "Measurement scale cannot distinguish the next probe",
    )
    return result


def limit(g, e):
    substantiate(g, e)
    require(
        not g.get("bracket") or probe(g) is None,
        "Account for the open interval before accepting the bound",
    )
    require(
        number(e["bound"]) == g["best"], "Confirm the strongest demonstrated safe value"
    )
    fields(e, "next_stricter")
    g.update(limited=True, target=g["best"], bracket=None)


def advance(g, e):
    """Use the same rules for a specialist's journal and Mira's ledger."""
    kind = e["kind"]
    if kind == "reopen":
        fields(e, "reason", "evidence")
        require(
            g["limited"] and g["best"] > 0, "Only a positive, closed target can reopen"
        )
        stretch(g, g["best"])
    else:
        {"trial": attempt, "bracket": bracket, "limit": limit}[kind](g, e)


def progress(g):
    state = {
        k: g[k]
        for k in (
            "measure",
            "direction",
            "baseline",
            "expected",
            "floor",
            "best",
            "target",
            "ambition",
            "limited",
        )
    }
    return state | {
        "next_probe": probe(g),
        "bracket": g.get("bracket"),
        "protected": g["best"] == g["floor"],
    }


def verify(goals, results, promoting=None, frozen=(), *, recheck_only=False):
    require(promoting is None or promoting in goals, "Unknown promotion metric")
    require(
        isinstance(results, dict) and results.keys() == goals.keys(),
        "Remeasure every tracked metric on this build",
    )
    for key, g in goals.items():
        row = results[key]
        fields(row, "evidence")
        require(
            row.get("safe") is True and row["evidence"] not in g["unsafe_evidence"],
            f"Recheck all guardrails on a safe build for {key}",
        )
        value = number(row["value"])
        require(not better(g, g["floor"], value), f"Regression in {key}")
        require(
            row["evidence"] not in g.get("candidate_evidence", []),
            f"Independently remeasure {key} and cite fresh evidence",
        )
        if recheck_only:
            continue
        if set(g["states"]).isdisjoint(frozen) and better(g, value, g["best"]):
            fields(row, "replication")
            require(
                row["replication"] != row["evidence"]
                and row["replication"]
                not in g["unsafe_evidence"] + g.get("candidate_evidence", []),
                f"Independently confirm the unexpected gain for {key}",
            )
        if key == promoting:
            require(
                better(g, g["best"], g["floor"]) and not better(g, g["best"], value),
                "Reproduce the best safe improvement before integrating",
            )
    # Do not bank an isolated win if a companion measurement failed.
    for key, g in goals.items():
        g.setdefault("candidate_evidence", []).append(results[key]["evidence"])
        if recheck_only:
            continue
        value = results[key]["value"]
        if set(g["states"]).isdisjoint(frozen) and better(g, value, g["floor"]):
            g["floor"] = value
            if better(g, value, g["best"]):
                g["candidate_evidence"].append(results[key]["replication"])
                g["best"] = value
                discard_disproved_bracket(g)
                if g["limited"] or not better(g, g["target"], value):
                    stretch(g, value)
