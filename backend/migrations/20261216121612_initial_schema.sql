CREATE TABLE lists (
    id               INTEGER PRIMARY KEY,
    -- SHA-256 of the invite token; the token itself is never stored.
    token_hash       BLOB    NOT NULL UNIQUE CHECK (length(token_hash) = 32),
    name             TEXT    NOT NULL CHECK (trim(name) <> ''),
    region           TEXT    NOT NULL DEFAULT 'DE' CHECK (length(region) = 2),
    created_at       INTEGER NOT NULL DEFAULT (unixepoch()),
    last_activity_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;

CREATE INDEX lists_last_activity_at_idx ON lists (last_activity_at);

CREATE TABLE members (
    id         INTEGER PRIMARY KEY,
    list_id    INTEGER NOT NULL REFERENCES lists (id) ON DELETE CASCADE,
    name       TEXT    NOT NULL CHECK (name = trim(name) AND name <> ''),
    -- Unicode-lowercased by the application; COLLATE NOCASE only folds ASCII.
    name_key   TEXT    NOT NULL,
    created_at INTEGER NOT NULL DEFAULT (unixepoch()),
    UNIQUE (list_id, name_key)
) STRICT;

CREATE TABLE entries (
    id                  INTEGER PRIMARY KEY,
    list_id             INTEGER NOT NULL REFERENCES lists (id) ON DELETE CASCADE,
    -- Both NULL for manual entries.
    provider            TEXT,
    external_id         TEXT,
    title               TEXT    NOT NULL CHECK (title = trim(title) AND title <> ''),
    -- Normalized by the application, like members.name_key.
    title_key           TEXT    NOT NULL,
    cover_url           TEXT,
    banner_url          TEXT,
    link_url            TEXT,
    note                TEXT,
    added_by_member_id  INTEGER REFERENCES members (id) ON DELETE SET NULL,
    added_at            INTEGER NOT NULL DEFAULT (unixepoch()),
    played_at           INTEGER,
    removed_at          INTEGER,
    CHECK ((provider IS NULL) = (external_id IS NULL)),
    -- Includes removed entries, so re-adding a game means restoring it.
    UNIQUE (list_id, provider, external_id)
) STRICT;

CREATE UNIQUE INDEX entries_title_key_idx ON entries (list_id, title_key);
CREATE INDEX entries_added_by_member_id_idx ON entries (added_by_member_id);
CREATE INDEX entries_provider_game_idx ON entries (provider, external_id)
    WHERE provider IS NOT NULL;

-- No row: price still loading. Otherwise free, priced, or neither (not sold in that region).
CREATE TABLE game_prices (
    provider         TEXT    NOT NULL,
    external_id      TEXT    NOT NULL,
    region           TEXT    NOT NULL CHECK (length(region) = 2),
    currency         TEXT    CHECK (length(currency) = 3),
    final_cents      INTEGER CHECK (final_cents >= 0),
    initial_cents    INTEGER CHECK (initial_cents >= 0),
    discount_percent INTEGER CHECK (discount_percent BETWEEN 0 AND 100),
    is_free          INTEGER NOT NULL DEFAULT 0 CHECK (is_free IN (0, 1)),
    fetched_at       INTEGER NOT NULL DEFAULT (unixepoch()),
    PRIMARY KEY (provider, external_id, region),
    CHECK (
        (currency IS NULL AND final_cents IS NULL AND initial_cents IS NULL AND discount_percent IS NULL)
        OR
        (is_free = 0 AND currency IS NOT NULL AND final_cents IS NOT NULL
         AND initial_cents IS NOT NULL AND discount_percent IS NOT NULL)
    )
) STRICT, WITHOUT ROWID;

-- No row: neutral.
CREATE TABLE votes (
    entry_id   INTEGER NOT NULL REFERENCES entries (id) ON DELETE CASCADE,
    member_id  INTEGER NOT NULL REFERENCES members (id) ON DELETE CASCADE,
    value      INTEGER NOT NULL CHECK (value IN (-1, 1, 2)),
    updated_at INTEGER NOT NULL DEFAULT (unixepoch()),
    PRIMARY KEY (entry_id, member_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX votes_member_id_idx ON votes (member_id);

CREATE TABLE ownerships (
    entry_id   INTEGER NOT NULL REFERENCES entries (id) ON DELETE CASCADE,
    member_id  INTEGER NOT NULL REFERENCES members (id) ON DELETE CASCADE,
    created_at INTEGER NOT NULL DEFAULT (unixepoch()),
    PRIMARY KEY (entry_id, member_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX ownerships_member_id_idx ON ownerships (member_id);
