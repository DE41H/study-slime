CREATE TABLE handouts (
    id INTEGER NOT NULL PRIMARY KEY,
    file_name TEXT NOT NULL,
    text TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
) STRICT;

CREATE TABLE concepts (
    id INTEGER NOT NULL PRIMARY KEY,
    handout_id INTEGER NOT NULL REFERENCES handouts (id) ON DELETE CASCADE,
    name TEXT NOT NULL COLLATE NOCASE,
    description TEXT NOT NULL,
    UNIQUE (handout_id, name)
) STRICT;

CREATE TABLE edges (
    prerequisite_id INTEGER NOT NULL REFERENCES concepts (id) ON DELETE CASCADE,
    concept_id INTEGER NOT NULL REFERENCES concepts (id) ON DELETE CASCADE,
    PRIMARY KEY (prerequisite_id, concept_id),
    CHECK (prerequisite_id <> concept_id)
) STRICT;

CREATE TABLE mastery (
    concept_id INTEGER NOT NULL PRIMARY KEY REFERENCES concepts (id) ON DELETE CASCADE,
    state TEXT NOT NULL DEFAULT 'unknown' CHECK (state IN ('unknown', 'unverified', 'known'))
) STRICT;

CREATE TABLE lessons (
    id INTEGER NOT NULL PRIMARY KEY,
    handout_id INTEGER NOT NULL REFERENCES handouts (id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    title TEXT NOT NULL,
    content TEXT,
    UNIQUE (handout_id, position)
) STRICT;

CREATE TABLE lesson_concepts (
    lesson_id INTEGER NOT NULL REFERENCES lessons (id) ON DELETE CASCADE,
    concept_id INTEGER NOT NULL REFERENCES concepts (id) ON DELETE CASCADE,
    PRIMARY KEY (lesson_id, concept_id)
) STRICT;

CREATE TABLE questions (
    id INTEGER NOT NULL PRIMARY KEY,
    lesson_id INTEGER NOT NULL REFERENCES lessons (id) ON DELETE CASCADE,
    prompt TEXT NOT NULL,
    expected_answer TEXT NOT NULL
) STRICT;

CREATE TABLE notes (
    lesson_id INTEGER NOT NULL PRIMARY KEY REFERENCES lessons (id) ON DELETE CASCADE,
    content TEXT NOT NULL
) STRICT;

CREATE TABLE events (
    id INTEGER NOT NULL PRIMARY KEY,
    lesson_id INTEGER NOT NULL REFERENCES lessons (id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('unknown_term', 'quiz_result')),
    term TEXT,
    question_id INTEGER REFERENCES questions (id) ON DELETE CASCADE,
    answer TEXT,
    passed INTEGER CHECK (passed IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CHECK (
        CASE kind
            WHEN 'unknown_term' THEN
                term IS NOT NULL AND question_id IS NULL AND answer IS NULL AND passed IS NULL
            WHEN 'quiz_result' THEN
                term IS NULL AND question_id IS NOT NULL AND answer IS NOT NULL AND passed IS NOT NULL
        END
    )
) STRICT;
