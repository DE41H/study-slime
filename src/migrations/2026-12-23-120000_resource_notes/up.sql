CREATE TABLE note_resources (
    note_id INTEGER NOT NULL REFERENCES notes (id) ON DELETE CASCADE,
    resource_id INTEGER NOT NULL REFERENCES resources (id) ON DELETE CASCADE,
    PRIMARY KEY (note_id, resource_id)
) STRICT;

CREATE TABLE preparations (
    resource_id INTEGER NOT NULL PRIMARY KEY REFERENCES resources (id) ON DELETE CASCADE,
    state TEXT NOT NULL DEFAULT 'wanted' CHECK (state IN ('wanted', 'paused', 'ready')),
    pages_done INTEGER NOT NULL DEFAULT 0,
    overview_id INTEGER REFERENCES notes (id) ON DELETE SET NULL,
    problem TEXT
) STRICT;
