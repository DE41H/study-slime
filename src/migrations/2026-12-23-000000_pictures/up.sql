CREATE TABLE page_counts (
    resource_id INTEGER NOT NULL PRIMARY KEY REFERENCES resources (id) ON DELETE CASCADE,
    pages INTEGER NOT NULL CHECK (pages >= 0)
) STRICT;

CREATE TABLE pictures (
    resource_id INTEGER NOT NULL REFERENCES resources (id) ON DELETE CASCADE,
    first_page INTEGER NOT NULL,
    last_page INTEGER NOT NULL,
    image TEXT,
    problem TEXT,
    PRIMARY KEY (resource_id, first_page, last_page),
    CHECK (first_page BETWEEN 1 AND last_page),
    CHECK (image IS NULL OR problem IS NULL)
) STRICT;
