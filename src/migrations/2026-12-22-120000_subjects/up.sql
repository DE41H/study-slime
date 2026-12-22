DROP TABLE events;
DROP TABLE notes;
DROP TABLE questions;
DROP TABLE lesson_concepts;
DROP TABLE lessons;
DROP TABLE mastery;
DROP TABLE edges;
DROP TABLE concepts;
DROP TABLE handouts;

CREATE TABLE subjects (
    id INTEGER NOT NULL PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE
) STRICT;

CREATE TABLE notes (
    id INTEGER NOT NULL PRIMARY KEY,
    subject_id INTEGER NOT NULL REFERENCES subjects (id) ON DELETE CASCADE,
    name TEXT NOT NULL COLLATE NOCASE,
    text TEXT NOT NULL DEFAULT '',
    mastery TEXT NOT NULL DEFAULT 'learning' CHECK (mastery IN ('learning', 'known')),
    UNIQUE (subject_id, name)
) STRICT;

CREATE TABLE resources (
    id INTEGER NOT NULL PRIMARY KEY,
    subject_id INTEGER NOT NULL REFERENCES subjects (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    media_type TEXT NOT NULL,
    added_by TEXT NOT NULL CHECK (added_by IN ('you', 'agent')),
    reading TEXT NOT NULL DEFAULT 'waiting' CHECK (reading IN ('waiting', 'read', 'unreadable')),
    content BLOB NOT NULL
) STRICT;

CREATE VIRTUAL TABLE passages USING fts5 (
    text,
    resource_id UNINDEXED,
    page UNINDEXED,
    tokenize = 'porter unicode61'
);

CREATE TRIGGER remove_passages AFTER DELETE ON resources BEGIN
    DELETE FROM passages WHERE resource_id = OLD.id;
END;

CREATE TABLE sessions (
    id INTEGER NOT NULL PRIMARY KEY,
    subject_id INTEGER REFERENCES subjects (id) ON DELETE SET NULL,
    name TEXT NOT NULL,
    placed_by_student INTEGER NOT NULL DEFAULT 0 CHECK (placed_by_student IN (0, 1))
) STRICT;

CREATE TABLE exchanges (
    id INTEGER NOT NULL PRIMARY KEY,
    session_id INTEGER NOT NULL REFERENCES sessions (id) ON DELETE CASCADE,
    question TEXT NOT NULL,
    agent_name TEXT,
    answer TEXT,
    error TEXT,
    note_id INTEGER REFERENCES notes (id) ON DELETE SET NULL,
    added_to_subject_id INTEGER REFERENCES subjects (id) ON DELETE SET NULL,
    CHECK (answer IS NULL OR (error IS NULL AND agent_name IS NOT NULL))
) STRICT;

CREATE TABLE agents (
    id TEXT NOT NULL PRIMARY KEY,
    key_ending TEXT
) STRICT;
