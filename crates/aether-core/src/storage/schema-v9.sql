-- 每个来源只保留近期常走的少量去向，不保存逐次访问日志。
CREATE TABLE directory_routes (
    origin TEXT NOT NULL,
    destination TEXT NOT NULL CHECK (destination <> origin),
    points INTEGER NOT NULL CHECK (points BETWEEN 1000 AND 16000),
    opened_at_ms INTEGER NOT NULL,
    PRIMARY KEY (origin, destination)
) STRICT;

CREATE TRIGGER forget_directory_routes AFTER DELETE ON collection_items
WHEN OLD.collection_kind = 'recent'
BEGIN
    DELETE FROM directory_routes WHERE origin = OLD.location_key OR destination = OLD.location_key;
END;

-- 手动选择独立于自动学习，清除最近使用不改变用户显式设置。
CREATE TABLE directory_preferences (
    location_key TEXT PRIMARY KEY,
    location_json TEXT NOT NULL CHECK (json_valid(location_json)),
    pinned INTEGER NOT NULL CHECK (pinned IN (0, 1))
) STRICT;
PRAGMA user_version = 9;
