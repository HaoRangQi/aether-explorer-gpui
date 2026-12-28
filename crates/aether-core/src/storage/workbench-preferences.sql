-- 可选扩展：旧版仍可按 v9 读写原方案，授权和全局预览器不进入这里。
CREATE TABLE IF NOT EXISTS workbench_preferences (
    profile_id TEXT PRIMARY KEY,
    payload_json TEXT NOT NULL CHECK (json_valid(payload_json) AND json_type(payload_json)='object')
) STRICT;

-- 旧客户端不知道扩展：切换 active 保留；删除或换掉方案内容时一并清理。
CREATE TRIGGER IF NOT EXISTS workbench_preferences_cleanup
AFTER UPDATE OF payload_json ON workbench_profiles
BEGIN
    DELETE FROM workbench_preferences WHERE NOT EXISTS (
        SELECT 1 FROM json_each(NEW.payload_json, '$.profiles') current
        JOIN json_each(OLD.payload_json, '$.profiles') previous ON previous.value = current.value
        WHERE json_extract(current.value, '$.id') = profile_id
    );
END;
