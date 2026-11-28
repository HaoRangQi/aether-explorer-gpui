-- Aether Explorer GPUI: proposed schema v1, documentation reference only.
-- This file has not been installed in either application and is not a migration
-- of the existing Tauri store. Execute only against a NEW, EMPTY SQLite database.
-- The application must read PRAGMA user_version before selecting a migration.
-- Existing/unsupported databases must never be reset to make this script work.
--
-- Production location:
-- ~/Library/Application Support/com.aether.explorer.gpui/aether.sqlite3
-- One AppServices -> one Store -> one Connection+Mutex. No network, filesystem
-- copying, or await while holding a transaction/connection lock.
-- JSON values contain public data and SecretId references only; secret values
-- never belong in this database. The typed repositories enforce that boundary.
-- JSON1 functions are required. In-memory SQLite reports journal_mode=memory;
-- WAL persistence must be checked separately on a real new-project database.

PRAGMA foreign_keys = ON;
PRAGMA journal_mode = WAL;
PRAGMA synchronous = FULL;
PRAGMA busy_timeout = 5000;

BEGIN IMMEDIATE;

CREATE TABLE settings (
    id              INTEGER PRIMARY KEY CHECK (id = 1),
    schema_version  INTEGER NOT NULL CHECK (schema_version = 1),
    revision        INTEGER NOT NULL CHECK (revision >= 0),
    payload_json    TEXT NOT NULL
                    CHECK (json_valid(payload_json)
                           AND json_type(payload_json) = 'object'),
    updated_at_ms   INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

-- location_key is a canonical, lossless identity string, excluding display text:
-- local:<base64 raw Unix path bytes>, or a canonical Remote record containing
-- connection ID and protocol path. It is NOT a hash and is NOT a display name.
-- location_json is the full Location/PathRecord public representation.
-- Favorites/Recent use collection_key=''; Tag uses the stable TagId string.
CREATE TABLE collection_items (
    collection_kind TEXT NOT NULL
                    CHECK (collection_kind IN ('favorites', 'recent', 'tag')),
    collection_key  TEXT NOT NULL DEFAULT '',
    location_key    TEXT NOT NULL CHECK (length(location_key) > 0),
    location_json   TEXT NOT NULL
                    CHECK (json_valid(location_json)
                           AND json_type(location_json) = 'object'),
    position        INTEGER NOT NULL CHECK (position >= 0),
    opened_at_ms    INTEGER CHECK (opened_at_ms IS NULL OR opened_at_ms >= 0),
    PRIMARY KEY (collection_kind, collection_key, location_key),
    CHECK ((collection_kind IN ('favorites', 'recent') AND collection_key = '')
           OR (collection_kind = 'tag' AND length(collection_key) > 0))
) STRICT;

CREATE INDEX collection_items_order
    ON collection_items (collection_kind, collection_key, position, location_key);

CREATE TABLE remote_connections (
    id              TEXT PRIMARY KEY NOT NULL CHECK (length(id) > 0),
    revision        INTEGER NOT NULL CHECK (revision >= 0),
    payload_json    TEXT NOT NULL
                    CHECK (json_valid(payload_json)
                           AND json_type(payload_json) = 'object'),
    updated_at_ms   INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

-- Public host keys are not credentials. Compare the actual key bytes before
-- authenticating; display a fingerprint only as a human-readable identifier.
CREATE TABLE host_trust (
    host            TEXT NOT NULL CHECK (length(host) > 0),
    port            INTEGER NOT NULL CHECK (port BETWEEN 1 AND 65535),
    algorithm       TEXT NOT NULL CHECK (length(algorithm) > 0),
    public_key_bytes BLOB NOT NULL CHECK (length(public_key_bytes) > 0),
    revision        INTEGER NOT NULL CHECK (revision >= 0),
    accepted_at_ms  INTEGER NOT NULL CHECK (accepted_at_ms >= 0),
    PRIMARY KEY (host, port, algorithm)
) STRICT;

-- Session status is a history status, not the live TaskState enum.
-- payload_json contains title/summary/sourceMeta/reason, not a duplicate effects
-- array. The operation_effects rows are the single source of effect details.
CREATE TABLE operation_sessions (
    id              TEXT PRIMARY KEY NOT NULL CHECK (length(id) > 0),
    timestamp_ms    INTEGER NOT NULL CHECK (timestamp_ms >= 0),
    source          TEXT NOT NULL CHECK (source IN ('manual', 'ai')),
    category        TEXT NOT NULL CHECK (category IN (
                        'rename', 'create-file', 'create-folder', 'copy', 'move',
                        'trash', 'compress', 'decompress', 'batch', 'other'
                    )),
    status          TEXT NOT NULL CHECK (status IN (
                        'success', 'partial', 'failed', 'cancelled',
                        'undone', 'undo_partial', 'undo_failed'
                    )),
    origin          TEXT NOT NULL CHECK (origin IN ('Native', 'LegacyImport')),
    can_undo        INTEGER NOT NULL CHECK (can_undo IN (0, 1)),
    search_text     TEXT NOT NULL DEFAULT '',
    payload_json    TEXT NOT NULL
                    CHECK (json_valid(payload_json)
                           AND json_type(payload_json) = 'object'),
    CHECK (origin != 'LegacyImport' OR can_undo = 0),
    CHECK (status != 'undone' OR can_undo = 0)
) STRICT;

CREATE INDEX operation_sessions_newest
    ON operation_sessions (timestamp_ms DESC, id);

CREATE INDEX operation_sessions_source_newest
    ON operation_sessions (source, timestamp_ms DESC, id);

CREATE TABLE operation_effects (
    session_id      TEXT NOT NULL,
    ordinal         INTEGER NOT NULL CHECK (ordinal >= 0),
    status          TEXT NOT NULL CHECK (status IN ('ok', 'fail', 'skipped', 'cancelled')),
    undo_state      TEXT NOT NULL DEFAULT 'not-requested'
                    CHECK (undo_state IN (
                        'not-requested', 'running', 'succeeded', 'failed',
                        'skipped', 'cancelled', 'unavailable'
                    )),
    payload_json    TEXT NOT NULL
                    CHECK (json_valid(payload_json)
                           AND json_type(payload_json) = 'object'),
    PRIMARY KEY (session_id, ordinal),
    FOREIGN KEY (session_id) REFERENCES operation_sessions(id) ON DELETE CASCADE
) STRICT;

-- These are facts about in-flight mutations and owned staging/backup identities.
-- Startup marks interrupted work; it must not replay a filesystem command.
-- kind/phase remain typed-repository values so adding an internal phase does not
-- require re-creating this table. The row is not a general command queue.
CREATE TABLE active_operations (
    id              TEXT PRIMARY KEY NOT NULL CHECK (length(id) > 0),
    kind            TEXT NOT NULL CHECK (length(kind) > 0),
    phase           TEXT NOT NULL CHECK (length(phase) > 0),
    updated_at_ms   INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    payload_json    TEXT NOT NULL
                    CHECK (json_valid(payload_json)
                           AND json_type(payload_json) = 'object')
) STRICT;

-- Only a confirmed, committed import is inserted here, in the SAME transaction
-- as its public business data. A failed preview/transaction returns a report to
-- the caller but is not recorded as a completed import. Source revision includes
-- selected source files' size/mtime/format and does not claim cryptographic proof.
CREATE TABLE import_runs (
    id                  TEXT PRIMARY KEY NOT NULL CHECK (length(id) > 0),
    source_descriptor   TEXT NOT NULL CHECK (length(source_descriptor) > 0),
    source_revision     TEXT NOT NULL CHECK (length(source_revision) > 0),
    status              TEXT NOT NULL DEFAULT 'completed' CHECK (status = 'completed'),
    completed_at_ms     INTEGER NOT NULL CHECK (completed_at_ms >= 0),
    report_json         TEXT NOT NULL
                        CHECK (json_valid(report_json)
                               AND json_type(report_json) = 'object')
) STRICT;

CREATE INDEX import_runs_source_revision
    ON import_runs (source_descriptor, source_revision);

-- Register prepared-set BEFORE writing a new versioned Keychain account.
-- Switching the public reference removes that intent and adds the old account
-- here in the same SQL transaction. Cleanup first excludes IDs still referenced
-- by public settings/connections. No secret value may be written in reason.
CREATE TABLE credential_cleanup (
    secret_id       TEXT PRIMARY KEY NOT NULL CHECK (length(secret_id) > 0),
    reason          TEXT NOT NULL CHECK (reason IN (
                        'prepared-set', 'superseded', 'cleared', 'deleted',
                        'cleanup-failed'
                    )),
    created_at_ms   INTEGER NOT NULL CHECK (created_at_ms >= 0)
) STRICT;

PRAGMA user_version = 1;
COMMIT;
