CREATE TABLE sites (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    feed_url TEXT NOT NULL UNIQUE,
    icon_url TEXT,
    last_error TEXT
) STRICT;

CREATE TABLE articles (
    id INTEGER PRIMARY KEY,
    site_id INTEGER NOT NULL REFERENCES sites (id) ON DELETE CASCADE,
    entry_key TEXT NOT NULL,
    title TEXT NOT NULL,
    link TEXT NOT NULL,
    published_at INTEGER,
    edition_day TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('new', 'opened', 'heard', 'dismissed', 'archived')),
    UNIQUE (site_id, entry_key)
) STRICT;

CREATE INDEX articles_by_state ON articles (state);
CREATE INDEX articles_by_day ON articles (edition_day);

CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
) STRICT;
