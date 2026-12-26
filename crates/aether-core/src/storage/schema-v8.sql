-- 只在原有最近记录上累加权重；移除、清空或淘汰该行时偏好一并消失。
ALTER TABLE collection_items ADD COLUMN visit_points INTEGER NOT NULL DEFAULT 1000
    CHECK (visit_points BETWEEN 1 AND 16000);
PRAGMA user_version = 8;
