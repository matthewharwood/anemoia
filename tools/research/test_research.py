"""Synthetic inputs only. Run python -m unittest discover -s tools/research."""

import io
import sqlite3
import tempfile
import unittest
from argparse import Namespace
from pathlib import Path

import dragaea
import notes
from store import connect, ingest, json_lines

SESSION = dict(type="session", id="demo/a", date="2026-01-01", game="demo",
               version="1", platform="desktop", source="player.html")
EVENT = dict(type="evidence", id="demo/a/event/0", session="demo/a", seconds=0,
             title="Result", body="Three found", sources=["events.csv"], kind="event",
             tags=["QUEST", "quests"], metrics={"items": 3})
NOTE = dict(type="note", id="reward", title="What survives?", kind="question",
            body="Check the bag", links={EVENT["id"]: "context"})


class Notebook(unittest.TestCase):
    def setUp(self):
        self.db = connect(Path(":memory:"), write=True)
        self.addCleanup(self.db.close)

    def rows(self, sql):
        return [tuple(row) for row in self.db.execute(sql)]

    def test_repeat_update_and_dry_run(self):
        source = [NOTE, EVENT, SESSION, dict(EVENT, tags=["quests"])]
        self.assertEqual(ingest(self.db, source, dry_run=True)["inserted"], 3)
        self.assertEqual(self.rows("SELECT id FROM sessions"), [])
        result = ingest(self.db, source)
        self.assertEqual((result["inserted"], result["duplicates"]), (3, 1))
        self.assertEqual(ingest(self.db, reversed(source))["unchanged"], 3)
        changed = [dict(EVENT, metrics={"items": 0}, tags=["return"]),
                   dict(NOTE, links={EVENT["id"]: "challenges"})]
        self.assertEqual(ingest(self.db, changed)["updated"], 2)
        self.assertEqual(self.rows("SELECT metric,value FROM measurements"), [("items", 0)])
        self.assertEqual(self.rows("SELECT tag FROM topic_trends"), [("return",)])
        self.assertEqual(self.rows("SELECT challenges,context FROM findings"), [(1, 0)])
        self.assertEqual(list(notes.show(self.db, EVENT["id"]))[1]["id"], NOTE["id"])

    def test_conflicts_and_dangling_links_roll_back(self):
        ingest(self.db, [SESSION, EVENT, NOTE])
        for problem in [
            dict(NOTE, id="other", title=" WHAT survives!! "),
            dict(NOTE, id=EVENT["id"]),
            dict(NOTE, links={"absent": "supports"}),
            {k: v for k, v in NOTE.items() if k != "links"},
            dict(EVENT, metrics={"bad": float("nan")}),
            dict(EVENT, session="other"),
            dict(EVENT, kind="frame", frame=-1),
            dict(EVENT, sources=[]),
            dict(EVENT, typo=2),
            dict(EVENT, body="conflicting copy"),
        ]:
            with self.subTest(problem=problem), self.assertRaises(ValueError):
                ingest(self.db, [dict(SESSION, version="2"), EVENT, problem])
            self.assertEqual(self.rows("SELECT version FROM sessions"), [("1",)])
            self.assertEqual(self.rows("SELECT role FROM links"), [("context",)])
        with self.assertRaisesRegex(ValueError, "duplicate JSON key"):
            list(json_lines(io.StringIO('{"id":1, "id":2}')))

    def test_session_denominators_and_global_findings(self):
        other = dict(EVENT, id="second/b/event/0", session="second/b", tags=[], metrics={})
        ingest(self.db, [SESSION, EVENT, dict(SESSION, id="second/b", game="second"),
                         other, dict(EVENT, id="demo/a/event/1", tags=[], metrics={}),
                         dict(EVENT, id="demo/a/frame/0", kind="frame", frame=0),
                         dict(EVENT, id="demo/a/route/0", kind="route", basis="gap"),
                         dict(NOTE, links={other["id"]: "supports", EVENT["id"]: "context"})])
        self.assertEqual(self.rows("SELECT sessions,games FROM findings"), [(2, 2)])
        rows = notes.query(self.db, Namespace(command="trends", tag="Quest", metric=None))
        self.assertEqual([(r["mentions"], r["total"], r["pct"]) for r in rows],
                         [(1, 2, 50.0), (0, 1, 0.0)])
        self.assertEqual(self.rows("SELECT samples FROM metric_trends WHERE kind='event'"), [(1,)])
        args = Namespace(text="THREE", tag="quest", kind="event", limit=5)
        self.assertEqual([r["id"] for r in notes.search(self.db, args)], [EVENT["id"]])

    def test_review_and_explicit_consolidation(self):
        extra = dict(NOTE, id="second", title="Check survival")
        ingest(self.db, [SESSION, EVENT, NOTE, extra])
        pair, = notes.query(self.db, Namespace(command="review"))
        self.assertEqual((pair["shared_evidence"], pair["same_wording"]), (EVENT["id"], 1))
        result = ingest(self.db, [SESSION, EVENT, NOTE], snapshot=True)
        self.assertEqual(result["outside_snapshot"], ["second"])
        with self.assertRaises(sqlite3.IntegrityError):
            ingest(self.db, [SESSION], snapshot=True, retire=["second", EVENT["id"]])
        self.assertEqual(self.rows("SELECT count(*) FROM notes"), [(2,)])
        ingest(self.db, [SESSION, EVENT, NOTE], snapshot=True, retire=["second"])
        self.assertEqual(self.rows("SELECT note FROM links"), [("reward",)])

    def test_read_only_and_bulk_example(self):
        guide = (Path(__file__).resolve().parents[2] / "docs/research.md").read_text(encoding="utf-8")
        example = guide.split("```jsonl\n")[1].split("```")[0]
        with tempfile.TemporaryDirectory() as root:
            path = Path(root) / "notes.sqlite3"
            db = connect(path, write=True)
            try:
                self.assertEqual(ingest(db, json_lines(io.StringIO(example)))["inserted"], 3)
            finally:
                db.close()
            db = connect(path)
            try:
                with self.assertRaises(sqlite3.OperationalError):
                    db.execute("DELETE FROM evidence")
            finally:
                db.close()


class Study(unittest.TestCase):
    def test_csv_sources_are_consolidated_by_recording(self):
        with tempfile.TemporaryDirectory() as root:
            folder = Path(root) / "2026-01-02"
            folder.mkdir()

            def write(name, contents):
                path = folder / name
                path.parent.mkdir(exist_ok=True, parents=True)
                path.write_text(contents, encoding="utf-8-sig")

            write("study.js", 'window.STUDY = {"version":"v1"};')
            write("events.csv", dragaea.EVENTS + '\n0,00:00,Home,quest,"A, B",Test,still.jpg\n')
            write("transitions.csv", dragaea.ROUTES +
                  "\nA,Open,B,menu,0,After gap,Unknown\nB,View,C,overlay,0,Observed,Seen\n")
            write("returns.csv", dragaea.RETURNS + "\n0,3,12,15,1,2,0,100,0,0,no\n")
            write("forecasts.csv", dragaea.FORECASTS + "\n1,0,100,200,37.5,37.5,0\n")
            write("encounters/events.csv", dragaea.FRAMES[1] +
                  "\n1.13,17,2,Loot,Leaf,,a.jpg,clip\n")
            write("encounters/short/events.csv", dragaea.FRAMES[2] +
                  "\n17,1.133,Loot,Single leaf,,1,0,15,replay,b.jpg\n")
            write("encounters/a.jpg", "")
            write("encounters/short/b.jpg", "")
            write("pause-indicator.csv", "superseded")
            write("pause-review/pause-indicator.csv", dragaea.PAUSES[0] +
                  "\n2.000,3.000,1.000,15,at clip edge,5,10,5\n")
            session, event, a, b, frame, pause = list(dragaea.records(Path(root)))
            self.assertEqual(session["id"], "dragaea/2026-01-02")
            self.assertEqual((event["body"], event["metrics"]["dr_acquired"]), ("A, B", 0))
            self.assertFalse(event["context"]["entry_recorded"])
            self.assertEqual(event["context"]["model"]["estimate_pct"], 37.5)
            self.assertNotEqual(a["id"], b["id"])
            self.assertEqual((a["basis"], b["basis"]), ("gap", "observed"))
            self.assertEqual((frame["frame"], frame["metrics"]["dr_drop"]), (17, 0))
            self.assertEqual(len(frame["sources"]), 6)
            self.assertEqual(pause["context"]["end"], "at clip edge")
            write("returns.csv", dragaea.RETURNS + "\n9,3,12,15,1,2,0,100,0,0,no\n")
            with self.assertRaisesRegex(ValueError, "returns.csv:2"):
                list(dragaea.records(Path(root)))
