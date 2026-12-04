CREATE TABLE settings_changes (
    id TEXT PRIMARY KEY NOT NULL,
    created_at_ms INTEGER NOT NULL,
    undo_of TEXT UNIQUE REFERENCES settings_changes(id),
    undone_by TEXT REFERENCES settings_changes(id),
    before_json TEXT NOT NULL,
    record_json TEXT NOT NULL
);
CREATE INDEX settings_changes_by_time ON settings_changes(created_at_ms DESC);
CREATE TABLE settings_wallpapers (
    source TEXT PRIMARY KEY NOT NULL,
    path_json TEXT NOT NULL
);
PRAGMA user_version=4;
