"""Read the Dragaea study's CSV exports, without executing the local player."""

import csv
import json
import math
import posixpath
import re
from contextlib import contextmanager
from datetime import date
from pathlib import Path


EVENTS = "Seconds,Time,Screen,Tags,Seen,Design reading,Frame"
ROUTES = "Start,Control or condition,Destination,Operation,Seconds,Basis,Effect"
RETURNS = ("Evidence_seconds,Last_floor,Reported_duration_seconds,Mastery,Monsters,"
           "Item_pieces,Dr_acquired,Purse_after,Successes,Failures,Entry_recorded")
FORECASTS = "Recording,Second,Party_EP,Recommended_EP,Shown_pct,Estimate_pct,Absolute_difference_pp"
FRAMES = (
    "part2_s,part2_frame,floor,cue,cue_end_exclusive_s,detail,shown_dr,non_coin_icons,evidence,clip",
    "seconds,frame,floor,kind,detail,dr_drop,evidence,clip",
    "frame,seconds,event,description,enemies,items,dr_drop,visible_frames,replay,still",
)
PAUSE = "First_visible_seconds,First_absent_seconds,Visible_seconds,Frames,End,Bright_frames,Dim_frames,"
PAYOUTS = ("event,source,first_frame,last_frame,first_s,visible_frames,"
           "speed,pieces,Dr,bag,whole_second_frame,still")
SALES = "frame,seconds,Dr,occupied,change,frame_file"
COUNTS = ("shown_dr", "non_coin_icons", "dr_drop", "enemies", "items", "visible_frames")


@contextmanager
def _table(path, *headers, optional=()):
    with path.open(encoding="utf-8-sig", newline="") as file:
        reader = csv.DictReader(file, strict=True)

        def checked():
            for row in reader:
                if None in row or None in row.values():
                    raise ValueError("wrong number of fields")
                for key, value in row.items():
                    if not value.strip() and key not in optional:
                        raise ValueError(f"missing {key}")
                yield row

        try:
            if reader.fieldnames not in [h.split(",") for h in headers]:
                raise ValueError("unexpected CSV header")
            yield checked()
        except (ValueError, KeyError, csv.Error) as exc:
            raise ValueError(f"{path}:{reader.line_num}: {exc}") from exc


def _count(value):
    if not value.isdecimal():
        raise ValueError(f"expected nonnegative integer, got {value!r}")
    return int(value)


def _evidence(session, kind, seconds, key, title, body, path, **fields):
    return dict(type="evidence", id=f"{session}/{kind}/{key}", session=session,
                kind=kind, seconds=seconds, title=title, body=body,
                sources=[path.as_posix()], **fields)


def _events(folder, session):
    events = {}
    path = folder / "events.csv"
    with _table(path, EVENTS) as rows:
        for row in rows:
            t = _count(row["Seconds"])
            if t in events:
                raise ValueError(f"duplicate event at {t}")
            event = _evidence(session, "event", t, t, row["Screen"], row["Seen"], path,
                              tags=row["Tags"].split(), reading=row["Design reading"])
            event["sources"].append((folder / row["Frame"]).as_posix())
            events[t] = event

    path = folder / "returns.csv"
    if path.exists():
        with _table(path, RETURNS) as rows:
            for row in rows:
                t = _count(row.pop("Evidence_seconds"))
                if t not in events or "metrics" in events[t]:
                    raise ValueError(f"expected one return per matching event at {t}")
                recorded = {"yes": True, "no": False}[row.pop("Entry_recorded")]
                events[t]["context"] = {"entry_recorded": recorded}
                events[t]["metrics"] = {k.lower(): _count(v) for k, v in row.items()}
                events[t]["sources"].append(path.as_posix())
    return events


def _forecasts(folder, events):
    # A comparison sheet can cite several recordings from the same day.
    path = folder / "forecasts.csv"
    if not path.exists():
        return
    with _table(path, FORECASTS) as rows:
        for row in rows:
            part = _count(row["Recording"])
            name = folder.name[:10] + ("" if part == 1 else f"-part-{part}")
            second = _count(row["Second"])
            if second not in events.get(name, {}):
                raise ValueError(f"no matching forecast event in {name} at {second}")
            event = events[name][second]
            shown = float(row["Shown_pct"])
            estimate = float(row["Estimate_pct"])
            diff = float(row["Absolute_difference_pp"])
            if not (0 <= shown <= 100 and math.isfinite(estimate) and diff >= 0 and
                    math.isclose(abs(shown - estimate), diff, abs_tol=0.0001)):
                raise ValueError("inconsistent forecast percentages")
            if "shown_pct" in event.get("metrics", {}):
                raise ValueError(f"duplicate forecast for {event['id']}")
            event.setdefault("metrics", {}).update(
                party_ep=_count(row["Party_EP"]), recommended_ep=_count(row["Recommended_EP"]), shown_pct=shown
            )
            model = dict(estimate_pct=estimate, absolute_difference_pp=diff)
            event.setdefault("context", {})["model"] = model
            event["sources"].append(path.as_posix())


def _routes(folder, session):
    path = folder / "transitions.csv"
    keys = set()
    with _table(path, ROUTES) as rows:
        for row in rows:
            t = _count(row["Seconds"])
            op = row["Operation"]
            key = f"{t}/{op}"
            if key in keys or not re.fullmatch(r"[a-z0-9_-]+", op):
                raise ValueError(f"duplicate or invalid route key {key}")
            keys.add(key)
            basis = {"After gap": "gap", "Observed": "observed"}[row["Basis"]]
            context = dict(start=row["Start"], control=row["Control or condition"],
                           destination=row["Destination"], operation=op)
            title = f"{row['Start']} → {row['Destination']} ({context['control']})"
            yield _evidence(session, "route", t, key, title, row["Effect"], path,
                            basis=basis, context=context)


def _pause(row):
    t = float(row["First_visible_seconds"])
    end = float(row["First_absent_seconds"])
    seconds = float(row["Visible_seconds"])
    counts = {k.lower(): _count(v) for k, v in row.items() if k.lower().endswith("frames")}
    n = counts["frames"]
    if (row["End"] not in ("observed", "at clip edge") or not math.isfinite(t) or t < 0
            or n == 0 or n != counts["bright_frames"] + counts["dim_frames"]
            or not math.isclose(seconds, n / 15, abs_tol=0.0005)
            or not math.isclose(end, (round(t * 15) + n) / 15, abs_tol=0.0005)):
        raise ValueError("inconsistent pause indicator interval")
    context = dict(end=row["End"], end_exclusive_s=end, **counts)
    body = f"Pause icon visible for {seconds} s ({n} frames)."
    if row["End"] == "at clip edge":
        body += " The clip ends with the icon still visible."
    return round(t * 15), t, "Pause indicator", body, {"pause_visible_seconds": seconds}, context


def _payout(row):
    first, last = _count(row["first_frame"]), _count(row["last_frame"])
    n, speed = _count(row["visible_frames"]), _count(row["speed"])
    pieces, dr = _count(row["pieces"]), _count(row["Dr"])
    if n == 0 or last - first + 1 != n:
        raise ValueError("inconsistent payout frame range")
    context = dict(floor=2, source=row["source"], event=_count(row["event"]), last_frame=last, speed=speed)
    if row["whole_second_frame"]:
        context["whole_second_frame"] = _count(row["whole_second_frame"])
    metrics = dict(dr_drop=dr, pieces=pieces, bag=_count(row["bag"]), visible_frames=n)
    unit = "piece" if pieces == 1 else "pieces"
    body = f"{pieces} {unit} and {dr} Dr shown for {n} frames at ×{speed}."
    return first, float(row["first_s"]), f"Payout · {row['source']}", body, metrics, context


def _sale(row):
    dr, occupied, change = _count(row["Dr"]), _count(row["occupied"]), _count(row["change"])
    metrics = dict(sale_purse_dr=dr, sale_occupied=occupied, sale_change_dr=change)
    body = f"Purse {dr} Dr, {occupied} occupied positions, change {change} Dr."
    return _count(row["frame"]), float(row["seconds"]), "Sale ledger", body, metrics, {}


def _encounter(row):
    frame = _count(row.get("frame") or row["part2_frame"])
    t = float(row.get("seconds") or row["part2_s"])
    title = row.get("kind") or row.get("cue") or row["event"]
    body = row.get("detail") or row.get("description") or title
    metrics = {k: _count(row[k]) for k in COUNTS if row.get(k)}
    context = {}
    if row.get("floor") and row["floor"] != "-":
        context["floor"] = _count(row["floor"])
    if row.get("cue_end_exclusive_s"):
        end = float(row["cue_end_exclusive_s"])
        if not math.isfinite(end) or end <= t:
            raise ValueError(f"invalid cue end {end}")
        context["cue_end_exclusive_s"] = end
    return frame, t, title, body, metrics, context


BLANKS = (*COUNTS, "floor", "detail", "cue_end_exclusive_s")
PAUSES = (PAUSE + "Prior_CSV_frames", PAUSE + "Occlusion_check_frames")
FRAME_FILES = (
    ("encounters/events.csv", _encounter, FRAMES, BLANKS),
    ("encounters/short/events.csv", _encounter, FRAMES, BLANKS),
    # The top-level pause export missed dimmed intervals. Only use the corrected review.
    ("pause-review/pause-indicator.csv", _pause, PAUSES, ()),
    ("floor2/payouts.csv", _payout, (PAYOUTS,), ("whole_second_frame",)),
    ("sales/ledger.csv", _sale, (SALES,), ()),
)


def _frames(folder, session):
    frames = {}
    for name, read, headers, blanks in FRAME_FILES:
        path = folder / name
        if not path.exists():
            continue
        with _table(path, *headers, optional=blanks) as rows:
            for row in rows:
                frame, t, title, body, metrics, context = read(row)
                if not math.isclose(t, frame / 15, abs_tol=0.005) or t < 0:
                    raise ValueError(f"invalid timestamp {t} for frame {frame}")
                sources = [path.as_posix()]
                still = row.get("still") or row.get("evidence") or row.get("frame_file")
                if still:
                    if not (path.parent / still).is_file():
                        raise ValueError(f"missing evidence still {still}")
                    sources.append((path.parent / still).as_posix())
                replay = row.get("replay") or row.get("clip")
                if replay:
                    sources.append(posixpath.normpath((path.parent / replay).as_posix()))

                # The shorter study revisits frames with millisecond precision.
                if frame not in frames:
                    frames[frame] = _evidence(session, "frame", t, frame, title, body, path,
                                              frame=frame, metrics={}, context={})
                item = frames[frame]
                if abs(item["seconds"] - t) > 0.01:
                    raise ValueError(f"conflicting time for frame {frame}")
                item["seconds"] = t
                for field, values in (("metrics", metrics), ("context", context)):
                    for key, value in values.items():
                        if item[field].setdefault(key, value) != value:
                            raise ValueError(f"conflicting {key} for frame {frame}")
                for field, value in (("title", title), ("body", body)):
                    if item[field] != value:
                        item[field] += " / " + value
                item["sources"] = list(dict.fromkeys(item["sources"] + sources))
    yield from frames.values()


def records(root: Path):
    """Yield a session followed by its observations, routes and frame evidence."""
    folders = [p for p in sorted(root.iterdir()) if p.is_dir()
               and re.fullmatch(r"\d{4}-\d{2}-\d{2}(?:-part-[1-9]\d*)?", p.name)]
    if not folders:
        raise ValueError(f"{root}: no dated study sessions")
    events = {p.name: _events(p, f"dragaea/{p.name}") for p in folders}
    for folder in folders:
        _forecasts(folder, events)
    for folder in folders:
        session = f"dragaea/{folder.name}"
        path = folder / "study.js"
        try:
            day = date.fromisoformat(folder.name[:10]).isoformat()
            source = path.read_text(encoding="utf-8-sig").strip()
            data = json.loads(source.removeprefix("window.STUDY =").removesuffix(";"))
            version = data["version"]
            if not isinstance(version, str) or not version.strip():
                raise ValueError("missing game version")
        except (KeyError, TypeError, ValueError) as exc:
            raise ValueError(f"{path}: {exc}") from exc
        yield dict(type="session", id=session, game="dragaea", date=day, version=version,
                   platform="Windows", source=(folder / "index.html").as_posix())
        yield from events[folder.name].values()
        yield from _routes(folder, session)
        yield from _frames(folder, session)
