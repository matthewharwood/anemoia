"""Local gameplay notebook. Run from the repository root. See docs/research.md."""

import argparse
import json
import sqlite3
import sys
from contextlib import closing
from pathlib import Path

import dragaea
from store import canonical_tag, connect, ingest, json_lines

HOME = Path("output/research")
STUDY = Path("output/dragaea-study")


def inputs(args):
    if args.command == "sync":
        if args.study.is_dir() or args.study != STUDY:
            yield from dragaea.records(args.study)
        paths = sorted(args.notes.glob("*.jsonl"))
    else:
        paths = args.files
    for path in paths:
        if str(path) == "-":
            yield from json_lines(sys.stdin)
        else:
            with path.open(encoding="utf-8-sig") as file:
                yield from json_lines(file)


def search(db, args):
    # Literal words, including game names and Unicode, without an FTS dependency.
    db.create_function("fold", 1, str.casefold)
    words = args.text.casefold().split()
    tests = ["instr(fold(id || ' ' || title || ' ' || body || ' ' || tags || ' ' || extra), ?)"] * len(words)
    if args.tag:
        tests.append("EXISTS (SELECT 1 FROM json_each(tags) WHERE value = ?)")
        words.append(canonical_tag(args.tag))
    if args.kind:
        tests.append("kind = ?")
        words.append(args.kind)
    sql = """
        WITH catalog AS (
            SELECT id, kind, title, body, tags, next_check AS extra, NULL AS replay,
                   NULL AS basis, NULL AS reading, next_check, 0 AS priority FROM notes
            UNION ALL
            SELECT id, kind, title, body, tags,
                   reading || ' ' || context || ' ' || game, replay, basis, reading, NULL, 1
            FROM timeline
        )
        SELECT id, kind, title, body, tags, basis, reading, next_check, replay FROM catalog
        WHERE """ + (" AND ".join(tests) or "1") + " ORDER BY priority, id LIMIT ?"
    return db.execute(sql, [*words, args.limit])


def show(db, key):
    note = db.execute("SELECT * FROM findings WHERE id=?", (key,)).fetchone()
    if note:
        yield note
        yield from db.execute("""
            SELECT l.role, t.*, s.context AS session_context FROM links l
            JOIN timeline t ON l.evidence=t.id JOIN sessions s ON s.id=t.session
            WHERE l.note=? ORDER BY t.date, t.session, t.seconds, t.id
        """, (key,))
        return
    item = db.execute("""
        SELECT t.*, s.context AS session_context FROM timeline t
        JOIN sessions s ON s.id=t.session WHERE t.id=?
    """, (key,)).fetchone()
    if not item:
        raise ValueError(f"no note or evidence with ID {key}")
    yield item
    yield from db.execute("""
        SELECT l.role, n.id, n.kind, n.title FROM notes n JOIN links l ON n.id=l.note
        WHERE l.evidence=? ORDER BY n.id
    """, (key,))


def query(db, args):
    if args.command == "review":
        # Candidates for human review. Different claims can legitimately cite the same moment.
        return db.execute("""
            WITH topics AS (SELECT n.id, tag.value AS tag FROM notes n, json_each(n.tags) tag),
            overlap AS (
                SELECT a.note AS first, b.note AS second, 'evidence' AS reason, a.evidence AS value
                FROM links a JOIN links b ON a.evidence=b.evidence AND a.note<b.note
                UNION ALL
                SELECT a.id, b.id, 'tags', group_concat(a.tag)
                FROM topics a JOIN topics b ON a.tag=b.tag AND a.id<b.id
                GROUP BY a.id, b.id HAVING count(*)>=2
                UNION ALL
                SELECT a.id, b.id, 'same wording', a.title
                FROM notes a JOIN notes b ON a.id<b.id AND
                     (a.title_key=b.title_key OR lower(a.body)=lower(b.body))
            )
            SELECT first, second,
                   group_concat(value) FILTER (WHERE reason='evidence') AS shared_evidence,
                   max(value) FILTER (WHERE reason='tags') AS shared_tags,
                   max(reason='same wording') AS same_wording
            FROM overlap GROUP BY first, second ORDER BY first, second
        """)
    if args.command == "search":
        return search(db, args)
    if args.command == "show":
        return show(db, args.id)
    if args.command == "trends":
        if args.metric:
            return db.execute("SELECT * FROM metric_trends WHERE metric=? "
                              "ORDER BY date,session,kind,basis", (args.metric,))
        tag = canonical_tag(args.tag) if args.tag else None
        return db.execute("SELECT * FROM topic_trends WHERE ? IS NULL OR tag=? "
                          "ORDER BY tag,date,session", (tag, tag))
    return db.execute(args.statement)


def cli():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--db", type=Path, default=HOME / "gameplay.sqlite3")
    commands = parser.add_subparsers(dest="command", required=True)
    sync = commands.add_parser("sync", help="upsert Dragaea study CSVs and local notebook files")
    sync.add_argument("--study", type=Path, default=STUDY)
    sync.add_argument("--notes", type=Path, default=HOME / "notes")
    sync.add_argument("--retire", action="append", default=[], metavar="ID",
                      help="remove a superseded note or evidence ID absent from the input files")
    upsert = commands.add_parser("upsert", help="load one or more JSONL files in a single transaction")
    upsert.add_argument("files", nargs="+", type=Path, metavar="FILE", help="use - for stdin")
    for cmd in (upsert, sync):
        cmd.add_argument("--dry-run", action="store_true", help="validate and roll back the batch")
    find = commands.add_parser("search", help="find canonical notes and source evidence")
    find.add_argument("text", nargs="?", default="")
    find.add_argument("--tag")
    find.add_argument("--kind")
    find.add_argument("--limit", type=int, default=20)
    commands.add_parser("show", help="expand a note or evidence ID with citations").add_argument("id")
    commands.add_parser("review", help="list notes sharing wording, evidence or multiple tags")
    trends = commands.add_parser("trends", help="compare topic coverage or numeric samples")
    group = trends.add_mutually_exclusive_group()
    group.add_argument("--tag")
    group.add_argument("--metric")
    commands.add_parser("sql", help="run a read-only SQLite query").add_argument("statement")
    return parser.parse_args()


def main():
    args = cli()
    if args.command in ("sync", "upsert"):
        path = Path(":memory:") if args.dry_run and not args.db.exists() else args.db
        with closing(connect(path, write=True)) as db:
            counts = ingest(db, inputs(args), args.dry_run, snapshot=args.command == "sync",
                            retire=getattr(args, "retire", []))
            print(json.dumps(dict(database=str(args.db), dry_run=args.dry_run, **counts)))
    else:
        with closing(connect(args.db)) as db:
            for result in query(db, args):
                row = dict(result)
                if args.command in ("search", "show"):
                    for field in ("tags", "sources", "metrics", "context"):
                        if isinstance(row.get(field), str):
                            row[field] = json.loads(row[field])
                print(json.dumps(row, ensure_ascii=False))


if __name__ == "__main__":
    sys.stdin.reconfigure(encoding="utf-8-sig")
    sys.stdout.reconfigure(encoding="utf-8")
    try:
        main()
    except (OSError, ValueError, sqlite3.Error) as error:
        sys.exit(f"research: {error}")
