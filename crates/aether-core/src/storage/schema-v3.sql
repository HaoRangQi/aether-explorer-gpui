-- 永久删除历史保留独立类型；迁移由 initialize 的写事务保护。
CREATE TABLE operation_sessions_v3 (
    id TEXT PRIMARY KEY NOT NULL CHECK (length(id) > 0),
    timestamp_ms INTEGER NOT NULL CHECK (timestamp_ms >= 0),
    source TEXT NOT NULL CHECK (source IN ('manual', 'ai')),
    category TEXT NOT NULL CHECK (category IN (
        'rename', 'create-file', 'create-folder', 'copy', 'move',
        'trash', 'delete', 'compress', 'decompress', 'batch', 'other'
    )),
    status TEXT NOT NULL CHECK (status IN (
        'success', 'partial', 'failed', 'cancelled',
        'undone', 'undo_partial', 'undo_failed'
    )),
    origin TEXT NOT NULL CHECK (origin IN ('Native', 'LegacyImport')),
    can_undo INTEGER NOT NULL CHECK (can_undo IN (0, 1)),
    search_text TEXT NOT NULL DEFAULT '',
    payload_json TEXT NOT NULL
        CHECK (json_valid(payload_json) AND json_type(payload_json) = 'object'),
    CHECK (origin != 'LegacyImport' OR can_undo = 0),
    CHECK (status != 'undone' OR can_undo = 0)
) STRICT;

INSERT INTO operation_sessions_v3 SELECT * FROM operation_sessions;
DROP TABLE operation_sessions;
ALTER TABLE operation_sessions_v3 RENAME TO operation_sessions;
CREATE INDEX operation_sessions_newest
    ON operation_sessions (timestamp_ms DESC, id);
CREATE INDEX operation_sessions_source_newest
    ON operation_sessions (source, timestamp_ms DESC, id);
PRAGMA user_version = 3;
