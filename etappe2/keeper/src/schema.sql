CREATE TABLE IF NOT EXISTS level (
    name     TEXT PRIMARY KEY,
    session  INTEGER NOT NULL,
    sequence INTEGER NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS account (
    id       TEXT PRIMARY KEY,
    name     TEXT NOT NULL,
    heritage TEXT
) STRICT;

CREATE TABLE IF NOT EXISTS figure (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    account    TEXT NOT NULL REFERENCES account (id),
    alive      INTEGER NOT NULL DEFAULT 1,
    custody    TEXT NOT NULL,
    belongings TEXT,
    body       TEXT,
    created_at INTEGER NOT NULL DEFAULT (unixepoch()),
    saved_at   INTEGER
) STRICT;

CREATE UNIQUE INDEX IF NOT EXISTS one_living_figure ON figure (account) WHERE alive = 1;

CREATE TABLE IF NOT EXISTS ground_item (
    level TEXT NOT NULL,
    key   TEXT NOT NULL,
    item  TEXT NOT NULL,
    PRIMARY KEY (level, key)
) STRICT;

CREATE TABLE IF NOT EXISTS death (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    figure     INTEGER NOT NULL REFERENCES figure (id),
    level      TEXT NOT NULL,
    at         INTEGER NOT NULL DEFAULT (unixepoch()),
    counted    INTEGER NOT NULL,
    report     TEXT NOT NULL,
    belongings TEXT
) STRICT;

CREATE TABLE IF NOT EXISTS group_member (
    account  TEXT PRIMARY KEY REFERENCES account (id),
    group_id INTEGER NOT NULL
) STRICT;
