-- The game never opens this file. Only the research CLI creates the local DB.
CREATE TABLE sessions (
    id TEXT PRIMARY KEY,
    game TEXT NOT NULL,
    date TEXT NOT NULL,
    version TEXT NOT NULL,
    platform TEXT NOT NULL,
    source TEXT NOT NULL,
    context TEXT NOT NULL
) STRICT;

CREATE TABLE evidence (
    id TEXT PRIMARY KEY,
    session TEXT NOT NULL REFERENCES sessions,
    kind TEXT NOT NULL CHECK (kind IN ('event','route','frame','reference')),
    basis TEXT NOT NULL CHECK (basis IN ('observed','gap','reported','documented')),
    seconds REAL CHECK (seconds >= 0),
    frame INTEGER CHECK (frame >= 0),
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    reading TEXT NOT NULL,
    sources TEXT NOT NULL CHECK (json_array_length(sources) > 0),
    tags TEXT NOT NULL CHECK (json_type(tags) = 'array'),
    context TEXT NOT NULL CHECK (json_type(context) = 'object'),
    metrics TEXT NOT NULL CHECK (json_type(metrics) = 'object'),
    CHECK (kind != 'frame' OR frame IS NOT NULL)
) STRICT;
CREATE INDEX timeline_order ON evidence(session, seconds);
CREATE UNIQUE INDEX frame_identity ON evidence(session, frame) WHERE kind = 'frame';

CREATE TABLE notes (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('trend','question','hypothesis','proposal','decision')),
    title TEXT NOT NULL,
    title_key TEXT NOT NULL,
    body TEXT NOT NULL,
    next_check TEXT NOT NULL,
    tags TEXT NOT NULL CHECK (json_type(tags) = 'array'),
    sources TEXT NOT NULL CHECK (json_type(sources) = 'array'),
    UNIQUE (kind, title_key)
) STRICT;

CREATE TABLE links (
    note TEXT NOT NULL REFERENCES notes,
    evidence TEXT NOT NULL REFERENCES evidence,
    role TEXT NOT NULL CHECK (role IN ('supports','challenges','context')),
    PRIMARY KEY (note, evidence)
) STRICT;
CREATE INDEX cited_by ON links(evidence);

CREATE VIEW timeline AS
SELECT s.game, s.date, s.version, s.platform, e.*,
       CASE WHEN e.seconds IS NULL THEN s.source
            ELSE s.source || '#t=' || e.seconds END AS replay
FROM evidence e JOIN sessions s ON s.id = e.session;

CREATE VIEW findings AS
SELECT n.id, n.kind, n.title, n.body, n.next_check, n.tags, n.sources,
       count(DISTINCT e.session) AS sessions, count(DISTINCT s.game) AS games,
       count(*) FILTER (WHERE l.role='supports') AS supports,
       count(*) FILTER (WHERE l.role='challenges') AS challenges,
       count(*) FILTER (WHERE l.role='context') AS context
FROM notes n LEFT JOIN links l ON l.note = n.id
LEFT JOIN evidence e ON e.id = l.evidence LEFT JOIN sessions s ON s.id = e.session
GROUP BY n.id;

-- A route, a close-up and a receipt can all describe one notebook entry.
-- Only sampled observations belong in the topic denominator.
CREATE VIEW topic_trends AS
WITH samples AS (
    SELECT session, tags FROM evidence WHERE kind = 'event' AND basis = 'observed'
), totals AS (
    SELECT session, count(*) AS total FROM samples GROUP BY session
), hits AS (
    SELECT session, tag.value AS tag, count(*) AS mentions
    FROM samples, json_each(samples.tags) tag GROUP BY session, tag.value
)
SELECT s.game, s.version, s.platform, s.date, session, tag,
       coalesce(mentions, 0) AS mentions, total,
       round(100.0 * coalesce(mentions, 0) / total, 1) AS pct
FROM totals JOIN sessions s ON s.id = totals.session
CROSS JOIN (SELECT DISTINCT tag FROM hits)
LEFT JOIN hits USING (session, tag);

CREATE VIEW measurements AS
SELECT t.game, t.version, t.platform, t.date, t.session, t.id, t.kind, t.basis,
       t.seconds, t.frame, t.context, m.key AS metric, m.value AS value
FROM timeline t, json_each(t.metrics) m;

CREATE VIEW metric_trends AS
SELECT game, version, platform, date, session, kind, basis, metric,
       count(*) AS samples, min(value) AS minimum, round(avg(value), 3) AS mean,
       max(value) AS maximum
FROM measurements
GROUP BY session, kind, basis, metric;

PRAGMA user_version = 1;
