"""Validate complete research records and commit a whole batch together."""

import json
import math
import re
import sqlite3
from collections import Counter
from datetime import date
from pathlib import Path

SCHEMA = Path(__file__).with_name("schema.sql")
TABLES = {"session": "sessions", "evidence": "evidence", "note": "notes"}
ROLES = {"supports", "challenges", "context"}
SLUG = re.compile(r"[a-z0-9]+(?:[-_./][a-z0-9]+)*")


def encode(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, allow_nan=False)


def unique_keys(pairs):
    obj = {}
    for key, value in pairs:
        if key in obj:
            raise ValueError(f"duplicate JSON key {key!r}")
        obj[key] = value
    return obj


def json_lines(file):
    for number, line in enumerate(file, 1):
        if line.strip():
            try:
                yield json.loads(line, object_pairs_hook=unique_keys)
            except ValueError as exc:
                raise ValueError(f"{getattr(file, 'name', '<input>')}:{number}: {exc}") from exc


def text(value, field):
    if not isinstance(value, str) or not value.strip() or "\0" in value:
        raise ValueError(f"expected nonempty text for {field}")
    return value.strip()


def slug(value):
    if not SLUG.fullmatch(text(value, "identifier")):
        raise ValueError(f"invalid identifier {value!r}")
    return value.strip()


def canonical_tag(value):
    tag = slug(text(value, "tag").casefold())
    return "quests" if tag == "quest" else tag


def number(value, field):
    if type(value) not in (float, int) or not math.isfinite(value):
        raise ValueError(f"invalid number for {field}")
    return value


def normalize(record):
    """Produce only known column names. Reject misspellings before touching SQLite."""
    if not isinstance(record, dict):
        raise ValueError("expected a JSON object")
    data = record.copy()
    kind = data.pop("type", None)
    if kind not in TABLES:
        raise ValueError(f"invalid record type {kind!r}")
    row = {"id": slug(data.pop("id", None))}
    links = {}

    def fields(required, optional=""):
        for key in required.split():
            row[key] = text(data.pop(key, None), key)
        for key in optional.split():
            row[key] = text(data.pop(key), key) if key in data else ""

    if kind == "session":
        fields("game date version platform source", "context")
        row["date"] = date.fromisoformat(row["date"]).isoformat()
    else:
        fields("kind title body")
        tags = data.pop("tags", [])
        sources = data.pop("sources", [])
        if not isinstance(tags, list) or not isinstance(sources, list):
            raise ValueError("tags and sources must be arrays")
        row["tags"] = encode(sorted({canonical_tag(tag) for tag in tags}))
        row["sources"] = encode(sorted({text(s, "source") for s in sources}))

    if kind == "evidence":
        fields("session", "reading")
        if not row["id"].startswith(row["session"] + "/"):
            raise ValueError("evidence ID must start with its session ID and /")
        row["basis"] = data.pop("basis", "observed")
        if row["kind"] == "reference" and row["basis"] not in ("reported", "documented"):
            raise ValueError("reference needs reported or documented basis")
        seconds = data.pop("seconds", None)
        if seconds is not None or row["kind"] != "reference":
            number(seconds, "seconds")
        row["seconds"] = seconds
        frame = data.pop("frame", None)
        if frame is not None and type(frame) is not int:
            raise ValueError("frame must be an integer")
        row["frame"] = frame
        context = data.pop("context", {})
        metrics = data.pop("metrics", {})
        if not isinstance(context, dict) or not isinstance(metrics, dict):
            raise ValueError("context and metrics must be objects")
        row["context"] = encode(context)
        row["metrics"] = encode({slug(k): number(v, k) for k, v in metrics.items()})

    if kind == "note":
        if "/" in row["id"]:
            raise ValueError("use a standalone slug for a note ID")
        fields("", "next_check")
        row["title_key"] = " ".join(re.findall(r"\w+", row["title"].casefold()))
        links = data.pop("links", None)
        if not isinstance(links, dict) or any(role not in ROLES for role in links.values()):
            raise ValueError("include the full links map (supports, challenges or context)")
        if row["kind"] == "trend" and not links:
            raise ValueError("a trend needs evidence links")
    if data:
        raise ValueError(f"unknown fields {sorted(data)}")
    return kind, row, links


def connect(path, *, write=False):
    if write:
        path.parent.mkdir(parents=True, exist_ok=True)
        db = sqlite3.connect(path, timeout=15)
    else:
        db = sqlite3.connect(path.resolve().as_uri() + "?mode=ro", uri=True)
        db.execute("PRAGMA query_only=ON")
    db.row_factory = sqlite3.Row
    db.execute("PRAGMA foreign_keys=ON")
    version = db.execute("PRAGMA user_version").fetchone()[0]
    if write and not version and not db.execute("SELECT 1 FROM sqlite_master").fetchone():
        db.executescript("BEGIN IMMEDIATE;\n" + SCHEMA.read_text(encoding="utf-8") + "\nCOMMIT;")
    elif version != 1 or not db.execute(
        "SELECT 1 FROM sqlite_master WHERE name='topic_trends' AND type='view'"
    ).fetchone():
        db.close()
        raise ValueError(f"unsupported research schema version {version}")
    return db


def save(db, kind, row, links):
    table = TABLES[kind]
    key = row["id"]
    old = db.execute(f"SELECT * FROM {table} WHERE id=?", (key,)).fetchone()
    if kind == "note":
        match = db.execute(
            "SELECT id FROM notes WHERE kind=? AND title_key=? AND id<>?",
            (row["kind"], row["title_key"], key)
        ).fetchone()
        if match:
            raise ValueError(f"same title as {match[0]}. Consolidate under that ID or clarify scope")
        existing = dict(db.execute("SELECT evidence,role FROM links WHERE note=?", (key,)))
        for ref in links:
            if not db.execute("SELECT 1 FROM evidence WHERE id=?", (ref,)).fetchone():
                raise ValueError(f"missing evidence {ref}")
    if old and dict(old) == row and (kind != "note" or existing == links):
        return "unchanged"

    # Column names are fixed by normalize(), never passed through from JSON.
    columns = ",".join(row)
    values = ",".join(":" + k for k in row)
    updates = ",".join(f"{k}=excluded.{k}" for k in row if k != "id")
    db.execute(f"INSERT INTO {table} ({columns}) VALUES ({values}) "
               f"ON CONFLICT(id) DO UPDATE SET {updates}", row)
    if kind == "note":
        db.execute("DELETE FROM links WHERE note=?", (key,))
        db.executemany("INSERT INTO links VALUES (?,?,?)",
                       [(key, ref, role) for ref, role in links.items()])
    return "updated" if old else "inserted"


def ingest(db, records, dry_run=False, *, snapshot=False, retire=()):
    """Validate and resolve dependencies regardless of input order.

    A snapshot reports rows outside the input set. Only explicitly retired
    IDs can disappear. Linked evidence is protected by foreign keys.
    """
    batch = {kind: {} for kind in TABLES}
    counts = Counter(inserted=0, updated=0, unchanged=0, duplicates=0)
    for record in records:
        try:
            kind, row, links = normalize(record)
            items = batch[kind]
            key = row["id"]
            if key in items:
                if items[key] != (row, links):
                    raise ValueError("conflicting records in this batch")
                counts["duplicates"] += 1
            items[key] = (row, links)
        except (ValueError, TypeError, OverflowError) as exc:
            identity = record.get("id") if isinstance(record, dict) else None
            raise ValueError(f"record {identity!r}: {exc}") from exc
    if not any(batch.values()):
        raise ValueError("empty batch")
    absent = {}
    with db:
        db.execute("BEGIN IMMEDIATE")
        if snapshot:
            for kind, table in TABLES.items():
                for (key,) in db.execute(f"SELECT id FROM {table}"):
                    if key not in batch[kind]:
                        absent[key] = table
        for key in set(retire):
            if absent.get(key) not in ("notes", "evidence"):
                raise ValueError(f"{key}: can only retire notes or evidence absent from the snapshot")
            if absent[key] == "notes":
                db.execute("DELETE FROM links WHERE note=?", (key,))
                db.execute("DELETE FROM notes WHERE id=?", (key,))
        for kind, items in batch.items():
            for key, (row, links) in items.items():
                try:
                    counts[save(db, kind, row, links)] += 1
                except (sqlite3.Error, ValueError, OverflowError) as exc:
                    raise ValueError(f"{key}: {exc}") from exc
        for key in set(retire):
            if absent.pop(key) == "evidence":
                db.execute("DELETE FROM evidence WHERE id=?", (key,))
            counts["retired"] += 1
        if dry_run:
            db.rollback()
    result = dict(counts)
    if absent:
        result["outside_snapshot"] = sorted(absent)
    return result
