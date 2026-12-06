CREATE TRIGGER IF NOT EXISTS code_plugins_format_insert
BEFORE INSERT ON code_plugin_registry
WHEN coalesce(json_type(NEW.payload_json,'$.formatVersion')='integer' AND json_extract(NEW.payload_json,'$.formatVersion')=2,0)=0
BEGIN SELECT RAISE(ABORT,'Code plugin registry requires formatVersion 2'); END;
CREATE TRIGGER IF NOT EXISTS code_plugins_format_update
BEFORE UPDATE OF payload_json ON code_plugin_registry
WHEN coalesce(json_type(NEW.payload_json,'$.formatVersion')='integer' AND json_extract(NEW.payload_json,'$.formatVersion')=2,0)=0
BEGIN SELECT RAISE(ABORT,'Code plugin registry requires formatVersion 2'); END;
CREATE TRIGGER IF NOT EXISTS code_plugins_singleton_delete
BEFORE DELETE ON code_plugin_registry
BEGIN SELECT RAISE(ABORT,'Code plugin registry singleton cannot be deleted'); END;
