-- Registry 继续使用原单行；格式标识阻止 v6 writer 丢弃关系与提供方选择。
UPDATE code_plugin_registry SET payload_json=json_set(payload_json,'$.formatVersion',2);
PRAGMA user_version = 7;
