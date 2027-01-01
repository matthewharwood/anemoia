"""Mira's local, single-writer checkpoint. Codex performs research, tests and Linear I/O."""

import argparse
import hashlib
import json
import re
from functools import cache
from pathlib import Path
from tempfile import NamedTemporaryFile
from time import gmtime, strftime

import first_light
import goals
from goals import fields, require
from roster import CALVIN, ROLES, ROOT, calvin_installed, method_digest, paths

# One CLI call owns one event. Read the playbooks once per invocation.
method = cache(method_digest)
SPECIALIST_EVENTS = {
    "checkpoint",
    "hold",
    "goal",
    "trial",
    "bracket",
    "limit",
    "reopen",
    "change",
    "review",
}
PROJECT = "https://linear.app/harwood/project/first-light-playtest-ac40f5f9106f"


def load(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def save(path, data):
    with NamedTemporaryFile(
        "w", encoding="utf-8", dir=path.parent, delete=False
    ) as tmp:
        json.dump(data, tmp, ensure_ascii=False, indent=2, allow_nan=False)
    Path(tmp.name).replace(path)


def fingerprint(manifest, root=ROOT):
    fields(manifest, "surface")
    states = manifest["states"]
    require(
        isinstance(states, dict) and states,
        "Inventory must name the states and journeys",
    )
    fields(states, *states)
    require(
        isinstance(manifest["inputs"], list) and manifest["inputs"],
        "List the build inputs",
    )
    paths = set()
    for name in manifest["inputs"]:
        p = (root / name).resolve()
        require(
            p.is_relative_to(root) and p != root and p.exists(), f"Invalid input {name}"
        )
        paths.update(f for f in (p.rglob("*") if p.is_dir() else [p]) if f.is_file())
    digest = hashlib.sha256()
    for p in sorted(paths):
        require(p.resolve().is_relative_to(root), "Keep inputs inside this checkout")
        digest.update(p.relative_to(root).as_posix().encode() + b"\0")
        with p.open("rb") as stream:
            for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(chunk)
    return digest.hexdigest()[:20]


def begin(manifest, build):
    return {
        "manifest": manifest,
        "build": build,
        "method": method(),
        "resume": None,
        "round": 1,
        "role": 1,
        "history": [],
        "questions": {},
        "goals": {},
        "gaps": {},
        "pending": None,
        "measured": True,
    }


def held(s):
    return {state for q in s["questions"].values() for state in q["states"]}


def feedback(s):
    """Return attributed player context, separate from approvals and held questions."""
    active = {}
    for event in s["history"]:
        if event["kind"] == "feedback":
            active.pop(event.get("supersedes"), None)
            active[event["comment"]] = {
                k: event[k]
                for k in ("issue", "topic", "category", "statement", "states", "comment")
            }
    return list(active.values())


def check_feedback(s, e):
    # Only the coordinator can perform the actual MCP read and check attribution.
    fields(e, "issue", "topic", "category", "statement", "comment", "readback")
    check_scope(e, s["manifest"]["states"].keys())
    require(e["category"] in {"preference", "decision", "observation", "question"},
            "Classify the player's statement")
    link = re.fullmatch(
        r"https://linear\.app/([\w-]+)/issue/([A-Z][A-Z0-9]*-\d+)(?:/[\w-]+)?#comment-([a-f0-9]{8})",
        e["comment"],
    )
    require(link and link[2] == e["issue"], "Use the read-back issue comment link")
    if s["manifest"]["surface"] == "First Light":
        require(link[1] == "harwood" and e["issue"].startswith("ARE-")
                and e.get("project") == "P-ARE-11", "Verify First Light project membership")
    require(e["statement"] in e["readback"], "Use an exact player excerpt from the readback")
    require(
        not any(h["kind"] == "feedback" and h["issue"] == e["issue"]
                and h["comment"].endswith("#comment-" + link[3]) for h in s["history"]),
        "Already ingested this feedback",
    )
    if "supersedes" in e:
        require(any(f["comment"] == e["supersedes"] and f["issue"] == e["issue"]
                    and f["topic"] == e["topic"] for f in feedback(s)),
                "Correct only a current statement about the same issue and topic")
    del e["readback"]  # Keep the attributable excerpt, never a whole external thread.


def unfinished(s):
    return [
        k for k, g in s["goals"].items() if not g["limited"] or g["floor"] != g["best"]
    ]


def current_method(s):
    # A legacy seed with no recorded reviews has no approvals to invalidate.
    return s.get("method") == method() or (
        "method" not in s and s["role"] == 1 and not s["history"]
    )


def header(s):
    require(1 <= s["role"] <= len(ROLES), "No active specialist")
    identity = {
        "round": s["round"],
        "role": s["role"],
        "build": s["build"],
        "skill": ROLES[s["role"] - 1][2],
    }
    version = [identity, method(), s["manifest"], sorted(held(s)), len(s["history"])]
    ticket = hashlib.sha256(json.dumps(version, sort_keys=True).encode()).hexdigest()[
        :20
    ]
    return identity | {"ticket": ticket}


def brief(s, manifest, build):
    require(not s["pending"], "Verify the pending Linear receipt first")
    require(current_method(s), "Refresh after a change to the review method")
    require(
        s["manifest"] == manifest and s["build"] == build,
        "Reconcile changed inputs first",
    )
    require(s["measured"], "Verify protected results before assigning another review")
    identity = header(s)
    role = ROLES[s["role"] - 1]
    readings = paths(role[2])
    frozen = held(s)
    decisions = {}
    questions = {}
    for event in s["history"]:
        if event["kind"] == "hold":
            questions[event["id"]] = event["question"]
        elif event["kind"] == "answers":
            for key, answer in event["answers"].items():
                if answer is not None:
                    decisions[key] = {"question": questions[key], "answer": answer}
    return {
        "header": identity,
        "method": method(),
        "surface": manifest["surface"],
        "role_name": role[1],
        "read": {
            k: (p.relative_to(ROOT) if p.is_relative_to(ROOT) else p).as_posix()
            for k, p in readings.items()
        },
        "missing_skill": None if "skill" in readings else role[2],
        "inputs": manifest["inputs"],
        "eligible": {k: v for k, v in manifest["states"].items() if k not in frozen},
        "frozen": sorted(frozen),
        "decisions": decisions,
        "player_feedback": feedback(s),
        "metrics": {
            k: goals.progress(g)
            | {"states": g["states"], "guardrails": g.get("guardrails")}
            for k, g in s["goals"].items()
        },
        "resume": s.get("resume"),
    }


def status(s, manifest, build):
    role = s["role"]
    if s["pending"]:
        action = "Verify the Linear comment and record its receipt"
    elif manifest != s["manifest"] or build != s["build"]:
        action = "Changed inputs. Record the change or refresh for an external revision"
    elif not current_method(s):
        action = "Review method changed. Refresh before assigning a specialist"
    elif not s["measured"]:
        action = "Remeasure protected metrics on this revision"
    elif role <= len(ROLES):
        action = ROLES[role - 1][1]
    elif s["questions"]:
        action = "Present one decision form"
    elif s["gaps"] or unfinished(s) or not s["measured"]:
        action = "Incomplete. Resolve evidence gaps and open targets, then refresh"
    else:
        action = "Full unchanged pass"
    return {
        "action": action,
        "skill": ROLES[role - 1][2] if role <= len(ROLES) else None,
        "method": s.get("method"),
        "current_method": method(),
        "method_changed": not current_method(s),
        "resume": s.get("resume")
        if role <= len(ROLES) and action == ROLES[role - 1][1]
        else None,
        "round": s["round"],
        "role": role,
        "build": build,
        "previous": s["build"],
        "needs_remeasurement": not s["measured"],
        "states": len(manifest["states"]),
        "frozen": sorted(held(s)),
        "gaps": s["gaps"],
        "questions": list(s["questions"]),
        "player_feedback_count": len(feedback(s)),
        "open_goals": unfinished(s),
        "metrics": {k: goals.progress(g) for k, g in s["goals"].items()},
    }


def restart(s, manifest, build):
    require(
        s["manifest"]["states"].keys() <= manifest["states"].keys(),
        "Preserve earlier states as regression or removal checks",
    )
    require(manifest["surface"] == s["manifest"]["surface"], "Surface changed")
    s.update(
        round=s["round"] + 1,
        role=1,
        gaps={},
        manifest=manifest,
        build=build,
        method=method(),
        resume=None,
    )


def check_scope(e, states):
    items = e["states"]
    require(
        isinstance(items, list) and items and set(items) <= states,
        "List affected, eligible state IDs",
    )


def change(s, e, manifest, build, eligible):
    fields(e, "target", "before", "after", "why", "checks", "evidence", "goal")
    require(build != s["build"], "No changed build input")
    check_scope(e, eligible)
    g = s["goals"][e["goal"]]
    require(
        set(g["states"]) <= eligible and set(g["states"]) & set(e["states"]),
        "The promoted metric must cover the change and avoid frozen states",
    )
    require(goals.better(g, g["best"], g["floor"]), "Demonstrate an improvement first")
    target = e["target"]
    require(
        re.fullmatch(r"https://linear\.app/[\w-]+/(?:issue|project)/[\w/-]+", target),
        "Use the verified Linear issue or project URL",
    )
    if manifest["surface"] == "First Light":
        require(
            target == PROJECT
            or re.fullmatch(
                r"https://linear\.app/harwood/issue/ARE-\d+(?:/[\w-]+)?", target
            ),
            "Use the First Light project or its verified ARE issue",
        )
    old = g["floor"]
    goals.verify(s["goals"], e["results"], e["goal"], held(s))
    marker = f"Mira-{s['round']}-{s['build'][:10]}-{build[:10]}"
    body = (
        f"**{manifest['surface']} · {ROLES[s['role'] - 1][1]} · {e['date']}**\n\n"
        f"{e['before']} → {e['after']}\n\n{e['why']}\n\n"
        f"{g['measure']} · {old} → {g['floor']} · expected {g['expected']} · "
        f"stretch {g['ambition']} · protected {g['floor']}\n\n"
        f"{e['checks']}\n\n{e['evidence']}\n\n"
        f"Restarting the full review at role 1.\n\n{marker}"
    )
    s["pending"] = {"target": target, "marker": marker, "body": body}
    e["comment"] = s["pending"]
    s["measured"] = True
    restart(s, manifest, build)


def record(s, e, manifest, build):
    """Validate a single event. The caller saves only after every check passes."""
    kind = e["kind"]
    require((e["round"], e["role"]) == (s["round"], s["role"]), "Stale round or role")
    require(
        bool(s["pending"]) == (kind == "receipt"), "Check the pending Linear receipt"
    )
    if kind not in ("refresh", "receipt"):
        require(current_method(s), "Refresh the changed review method")
        s["method"] = method()
    if kind in SPECIALIST_EVENTS:
        require(s["measured"], "Recheck all protected results first")
        require(
            all(e.get(k) == v for k, v in header(s).items()),
            "Stale or mismatched specialist. Read the current brief",
        )
        if e["skill"] == CALVIN and not calvin_installed():
            require(
                kind == "review" and e.get("checks") == {},
                "Calvin is unavailable. Record every eligible state as a gap",
            )
    if kind not in ("change", "refresh", "receipt"):
        require(
            manifest == s["manifest"] and build == s["build"],
            "Build or inventory changed",
        )
    e["date"] = strftime("%Y-%m-%d %H:%M UTC", gmtime())
    e["build"] = s["build"]
    e["method"] = s.get("method")
    eligible = s["manifest"]["states"].keys() - held(s)
    if kind == "receipt":
        fields(e, "comment_id", "marker")
        require(e["marker"] == s["pending"]["marker"], "Read back the exact marker")
        require(
            not any(h.get("comment_id") == e["comment_id"] for h in s["history"]),
            "Comment already recorded",
        )
        s["pending"] = None
    elif kind == "feedback":
        check_feedback(s, e)
        # New review context invalidates older sign-offs, never creates one.
        # There is no code change and no earned measurement is discarded.
        if s["role"] > 1:
            restart(s, manifest, build)
    elif kind == "refresh":
        fields(e, "reason")
        s["measured"] = not s["goals"]
        restart(s, manifest, build)
    elif kind == "answers":
        require(
            s["role"] > len(ROLES) and isinstance(e["answers"], dict) and e["answers"],
            "Finish all roles before answering",
        )
        require(
            e["answers"].keys() == s["questions"].keys(),
            "Return one batch, using null for deferred items",
        )
        require(any(e["answers"].values()), "All decisions still pending")
        for key in e["answers"]:
            if e["answers"][key] is None:
                continue
            fields(e["answers"], key)
            s["questions"].pop(key)
        restart(s, manifest, build)
    elif kind == "verify":
        require(not s["measured"], "Verify only after refreshing an existing baseline")
        goals.verify(s["goals"], e["results"], frozen=held(s))
        s["measured"] = True
    elif s["role"] > len(ROLES):
        raise ValueError("Pass has ended. Refresh to continue")
    elif kind == "checkpoint":
        fields(e, "evidence", "next", "finding")
        check_scope(e, eligible)
        s["resume"] = {k: e[k] for k in ("states", "evidence", "next", "finding")}
    elif kind == "hold":
        if isinstance(e.get("options"), list):
            items = e["options"]
            require(
                len(items) >= 2
                and all(isinstance(x, str) and x.strip() for x in items)
                and len({x.strip().casefold() for x in items}) == len(items),
                "List distinct options with consequences",
            )
            e["options"] = "\n".join(f"- {x.strip()}" for x in items)
        fields(e, "id", "question", "evidence", "options", "recommendation")
        require(
            not any(h["kind"] == "hold" and h["id"] == e["id"] for h in s["history"]),
            "Use a stable, unique ID per decision",
        )
        check_scope(e, s["manifest"]["states"].keys())
        s["questions"][e["id"]] = e
        s["resume"] = None
    elif kind == "goal":
        fields(e, "id")
        require(e["id"] not in s["goals"], "Preserve the existing metric")
        check_scope(e, eligible)
        s["goals"][e["id"]] = goals.create(e)
    elif kind in ("trial", "bracket", "limit", "reopen"):
        g = s["goals"][e["id"]]
        require(set(g["states"]) <= eligible, "Frozen decision")
        e["aim"] = g["target"]
        goals.advance(g, e)
    elif kind == "change":
        change(s, e, manifest, build, eligible)
    elif kind == "review":
        checks, gaps = e["checks"], e["gaps"]
        require(isinstance(checks, dict) and isinstance(gaps, dict), "Use state maps")
        require(
            checks.keys().isdisjoint(gaps) and checks.keys() | gaps.keys() == eligible,
            "Review every eligible state once. Separate missing evidence",
        )
        fields(checks, *checks)
        fields(gaps, *gaps)
        evaluation = e.get("evaluation")
        fields(evaluation, "outcome")
        if eligible and e["skill"] == CALVIN and not calvin_installed():
            require(evaluation["outcome"] == "gap", "Record Calvin's missing evidence")
        elif eligible:
            fields(e, "research", "creative", "craft", "science", "counterexample")
            fields(
                evaluation,
                "criterion",
                "control",
                "challenge",
                "result",
                "evidence",
                "next",
            )
            require(
                evaluation["outcome"] == ("gap" if gaps else "tested"),
                "Distinguish missing evidence from tested results",
            )
        else:
            require(
                evaluation["outcome"] == "frozen", "Leave all frozen content untouched"
            )
        if gaps:
            s["gaps"][str(s["role"])] = gaps
        s["resume"] = None
        s["role"] += 1
    else:
        raise ValueError(f"Unknown event {kind}")
    s["history"].append(e)


def form(s):
    require(s["role"] > len(ROLES) and s["questions"], "No final decision form yet")
    lines = [
        "# Decisions for " + s["manifest"]["surface"],
        "",
        "Reply once with each ID and your choice or a different answer.",
        "",
    ]
    for key, q in s["questions"].items():
        lines.extend(
            [
                f"## {key} · {q['question']}",
                "",
                ", ".join(q["states"]),
                "",
                q["evidence"],
                "",
                q["options"],
                "",
                q["recommendation"],
                "",
                f"**{key}**  ____________________",
                "",
            ]
        )
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("run", help="stable surface slug under output/ui-research")
    parser.add_argument(
        "command",
        choices=["seed", "start", "status", "brief", "record", "form", "comment", "feedback"],
    )
    parser.add_argument("event", nargs="?", type=Path, help="JSON file for record")
    args = parser.parse_args()
    require(re.fullmatch(r"[a-z0-9][a-z0-9-]*", args.run), "Use a lowercase run slug")
    folder = ROOT / "output/ui-research" / args.run
    folder.mkdir(parents=True, exist_ok=True)
    inventory, ledger = folder / "inventory.json", folder / "ledger.json"
    if args.command == "seed":
        require(
            not inventory.exists() and not ledger.exists(),
            "Resume the existing inventory",
        )
        save(inventory, first_light.inventory(ROOT))
        print(inventory)
        return
    manifest = load(inventory)
    build = fingerprint(manifest)
    if args.command == "start":
        require(not ledger.exists(), "Use status to resume")
        s = begin(manifest, build)
        save(ledger, s)
    else:
        s = load(ledger)
    if args.command == "record":
        require(args.event is not None, "Supply one event file")
        record(s, load(args.event), manifest, build)
        save(ledger, s)
    elif args.command == "feedback":
        print(json.dumps(feedback(s), indent=2))
        return
    elif args.command == "brief":
        print(json.dumps(brief(s, manifest, build), indent=2))
        return
    elif args.command == "form":
        require(
            manifest == s["manifest"] and build == s["build"] and current_method(s),
            "Refresh the changed inventory",
        )
        path = folder / "decisions.md"
        path.write_text(form(s), encoding="utf-8")
        print(path)
        return
    elif args.command == "comment":
        require(s["pending"], "No pending comment")
        print(json.dumps(s["pending"], indent=2))
        return
    print(json.dumps(status(s, manifest, build), indent=2))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, TypeError, KeyError, OverflowError) as exc:
        raise SystemExit(f"Checkpoint error: {exc}") from exc
