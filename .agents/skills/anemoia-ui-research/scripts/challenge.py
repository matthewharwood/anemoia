"""Replay a private JSONL study or validate one new event before saving it."""

import argparse
import json
from io import StringIO
from pathlib import Path
from tempfile import NamedTemporaryFile

import goals
from goals import fields, require
from roster import STUDY_SKILLS, specialist_digest


def replay(lines):
    tracked = {}
    skill = None
    method = None
    for index, line in enumerate(lines, 1):
        if not line.strip():
            continue
        try:
            event = json.loads(line)
            fields(event, "kind", "id")
            key = event["id"]
            if skill is None:
                skill = event["skill"]
                method = event.get("method")
                require(
                    skill in STUDY_SKILLS,
                    "Choose one registered studio specialist",
                )
            require(
                event.get("skill", skill) == skill,
                "Do not mix specialties in a journal",
            )
            kind = event["kind"]
            if "method" in event and event["method"] != method:
                require(
                    kind == "verify",
                    "Recheck existing goals before changing the study method",
                )
                fields(event, "bridge", "method")
                method = event["method"]
            if kind == "goal":
                require(key not in tracked, "Preserve existing goals")
                tracked[key] = goals.create(event)
            elif kind in ("protect", "verify"):
                fields(event, "holdout")
                require(key in tracked, "Unknown metric")
                goals.verify(
                    tracked,
                    event["results"],
                    promoting=key if kind == "protect" else None,
                    recheck_only=kind == "verify",
                )
            elif kind in ("trial", "bracket", "limit", "reopen"):
                goals.advance(tracked[key], event)
            else:
                raise ValueError(f"Unknown event {kind}")
        except (KeyError, ValueError, TypeError, ArithmeticError) as exc:
            raise ValueError(f"Journal line {index}: {exc}") from exc
    require(tracked, "Start with a goal")
    metrics = {k: goals.progress(g) for k, g in tracked.items()}
    return {
        "skill": skill,
        "method": method,
        "metrics": metrics,
        "open": [
            k for k, m in metrics.items() if not (m["limited"] and m["protected"])
        ],
    }


def journal(path, event_path=None):
    """One researcher owns a study. A rejected event leaves both inputs intact."""
    if event_path is None:
        with path.open(encoding="utf-8-sig") as stream:
            result = replay(stream)
        live = specialist_digest(result["skill"])
    else:
        require(path.suffix.lower() == ".jsonl", "Save a study to a JSONL file")
        event = json.loads(event_path.read_text(encoding="utf-8-sig"))
        fields(event, "kind", "id")
        previous = path.read_bytes() if path.exists() else b""
        body = previous.decode("utf-8-sig")
        existing = replay(StringIO(body, newline=None)) if body.strip() else None
        skill = existing["skill"] if existing else event["skill"]
        live = specialist_digest(skill)
        require(
            event.get("method", live) == live, "Check the current specialist method"
        )
        if existing is None or existing["method"] != live:
            event["method"] = live
        line = json.dumps(event, ensure_ascii=False, allow_nan=False)
        separator = b"\n" if body and not body.endswith(("\n", "\r")) else b""
        proposed = previous + separator + line.encode() + b"\n"
        result = replay(StringIO(proposed.decode("utf-8-sig"), newline=None))
        path.parent.mkdir(parents=True, exist_ok=True)
        with NamedTemporaryFile("wb", dir=path.parent, delete=False) as tmp:
            tmp.write(proposed)
        Path(tmp.name).replace(path)
    result["current_method"] = live
    result["needs_comparison"] = result["method"] != live
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "journal", type=Path, help="UTF-8 JSONL under output/ui-research/"
    )
    parser.add_argument(
        "--record",
        type=Path,
        metavar="EVENT.json",
        help="Validate and append one event to this journal",
    )
    args = parser.parse_args()
    print(json.dumps(journal(args.journal, args.record), indent=2, allow_nan=False))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError) as exc:
        raise SystemExit(f"Challenge error: {exc}") from exc
