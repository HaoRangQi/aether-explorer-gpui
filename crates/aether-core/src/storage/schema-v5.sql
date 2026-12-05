CREATE TABLE plugin_registry (
    id              INTEGER PRIMARY KEY CHECK (id = 1),
    payload_json    TEXT NOT NULL
                    CHECK (json_valid(payload_json)
                           AND json_type(payload_json) = 'object'),
    updated_at_ms   INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

PRAGMA user_version = 5;
