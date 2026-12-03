-- 在一致性 v1 备份完成后，由迁移事务执行。
CREATE TABLE file_trays (
    id              TEXT PRIMARY KEY NOT NULL CHECK (length(id) > 0),
    name            TEXT NOT NULL UNIQUE CHECK (length(trim(name)) > 0),
    position        INTEGER NOT NULL CHECK (position >= 0)
) STRICT;

CREATE TABLE file_tray_items (
    id              TEXT PRIMARY KEY NOT NULL CHECK (length(id) > 0),
    tray_id         TEXT NOT NULL,
    location_key    TEXT NOT NULL CHECK (length(location_key) > 0),
    location_json   TEXT NOT NULL CHECK (json_valid(location_json)),
    identity_json   TEXT NOT NULL CHECK (json_valid(identity_json)),
    position        INTEGER NOT NULL CHECK (position >= 0),
    UNIQUE (tray_id, location_key),
    FOREIGN KEY (tray_id) REFERENCES file_trays(id) ON DELETE CASCADE
) STRICT;

CREATE INDEX file_tray_items_order ON file_tray_items(tray_id, position, id);

PRAGMA user_version = 2;
