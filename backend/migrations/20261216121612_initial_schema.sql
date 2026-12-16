-- Initial schema
--
-- Conventions:
--   * Timestamps are INTEGER unix seconds (UTC), defaulting to unixepoch().
--   * Money is INTEGER cents plus an ISO 4217 currency code (NF-4).
--   * All tables are STRICT so SQLite enforces column types.

-- UC-1..4, UC-25, NF-1
CREATE TABLE lists (
    id               INTEGER PRIMARY KEY,
    -- SHA-256 of the invite token; the token itself is never stored.
    token_hash       BLOB    NOT NULL UNIQUE CHECK (length(token_hash) = 32),
    name             TEXT    NOT NULL CHECK (trim(name) <> ''),
    -- ISO 3166-1 alpha-2 country code, used for provider prices.
    region           TEXT    NOT NULL DEFAULT 'DE' CHECK (length(region) = 2),
    created_at       INTEGER NOT NULL DEFAULT (unixepoch()),
    -- Bumped at most once per day on any access with a valid token.
    last_activity_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;

CREATE INDEX lists_last_activity_at_idx ON lists (last_activity_at);

-- UC-5..9
CREATE TABLE members (
    id         INTEGER PRIMARY KEY,
    list_id    INTEGER NOT NULL REFERENCES lists (id) ON DELETE CASCADE,
    -- Display name, trimmed by the application.
    name       TEXT    NOT NULL CHECK (name = trim(name) AND name <> ''),
    -- Unicode-lowercased name, computed by the application. COLLATE NOCASE
    -- would only fold ASCII, so "Jörg" and "JÖRG" would not collide.
    name_key   TEXT    NOT NULL,
    created_at INTEGER NOT NULL DEFAULT (unixepoch()),
    UNIQUE (list_id, name_key)
) STRICT;

-- UC-10..14, UC-20..24
CREATE TABLE entries (
    id                  INTEGER PRIMARY KEY,
    list_id             INTEGER NOT NULL REFERENCES lists (id) ON DELETE CASCADE,
    -- Both set for provider games (e.g. 'steam', '570'), both NULL for manual entries.
    provider            TEXT,
    external_id         TEXT,
    -- Fixed when the entry is added; provider renames are not applied.
    title               TEXT    NOT NULL CHECK (title = trim(title) AND title <> ''),
    -- Normalized title, computed by the application: Unicode-lowercased,
    -- ™/®/© stripped, whitespace collapsed (see members.name_key).
    title_key           TEXT    NOT NULL,
    cover_url           TEXT,
    link_url            TEXT,
    note                TEXT,
    -- NULL once the member has been removed ("von ehemaligem Mitglied").
    added_by_member_id  INTEGER REFERENCES members (id) ON DELETE SET NULL,
    added_at            INTEGER NOT NULL DEFAULT (unixepoch()),
    played_at           INTEGER,
    removed_at          INTEGER,
    CHECK ((provider IS NULL) = (external_id IS NULL)),
    -- A provider game appears once per list (removed ones included, so re-adding
    -- means restoring).
    UNIQUE (list_id, provider, external_id)
) STRICT;

-- A title appears once per list, across provider and manual entries
-- (removed ones included, as above).
CREATE UNIQUE INDEX entries_title_key_idx ON entries (list_id, title_key);

CREATE INDEX entries_added_by_member_id_idx ON entries (added_by_member_id);
CREATE INDEX entries_provider_game_idx ON entries (provider, external_id)
    WHERE provider IS NOT NULL;

-- UC-14, UC-15, UC-4
-- Current price per game and region, shared across lists; no history. A missing
-- row means "Preis wird geladen"; otherwise a row is either free (is_free = 1),
-- has a price, or has neither (no price in that region, e.g. not sold there or
-- not released yet). Rows are refreshed when a list that contains the game
-- is accessed and fetched_at is older than an hour, and deleted once no active
-- entry in a list with that region references them.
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

-- UC-16, UC-17, UC-19
-- Neutral means no row.
CREATE TABLE votes (
    entry_id   INTEGER NOT NULL REFERENCES entries (id) ON DELETE CASCADE,
    member_id  INTEGER NOT NULL REFERENCES members (id) ON DELETE CASCADE,
    value      INTEGER NOT NULL CHECK (value IN (-1, 1, 2)),
    updated_at INTEGER NOT NULL DEFAULT (unixepoch()),
    PRIMARY KEY (entry_id, member_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX votes_member_id_idx ON votes (member_id);

-- UC-18, UC-19
CREATE TABLE ownerships (
    entry_id   INTEGER NOT NULL REFERENCES entries (id) ON DELETE CASCADE,
    member_id  INTEGER NOT NULL REFERENCES members (id) ON DELETE CASCADE,
    created_at INTEGER NOT NULL DEFAULT (unixepoch()),
    PRIMARY KEY (entry_id, member_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX ownerships_member_id_idx ON ownerships (member_id);
