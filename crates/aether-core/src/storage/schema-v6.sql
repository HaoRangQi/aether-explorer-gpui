CREATE TABLE code_plugin_registry (
    id              INTEGER PRIMARY KEY CHECK (id = 1),
    revision        INTEGER NOT NULL CHECK (revision >= 0),
    payload_json    TEXT NOT NULL CHECK (json_valid(payload_json) AND json_type(payload_json) = 'object'),
    updated_at_ms   INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

CREATE TABLE workbench_profiles (
    id              INTEGER PRIMARY KEY CHECK (id = 1),
    revision        INTEGER NOT NULL CHECK (revision >= 0),
    payload_json    TEXT NOT NULL CHECK (json_valid(payload_json) AND json_type(payload_json) = 'object'),
    updated_at_ms   INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

INSERT INTO code_plugin_registry VALUES(1,0,'{"installed":[]}',0);
INSERT INTO workbench_profiles VALUES(1,0,'{"profiles":[],"active":null}',0);

PRAGMA user_version = 6;
