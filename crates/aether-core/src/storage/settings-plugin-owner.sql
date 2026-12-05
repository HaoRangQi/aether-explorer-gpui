CREATE TRIGGER IF NOT EXISTS settings_plugins_owner_insert
BEFORE INSERT ON settings
WHEN json_type(NEW.payload_json, '$.plugins') IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'Plugin settings moved to plugin_registry; reopen with the current application');
END;

CREATE TRIGGER IF NOT EXISTS settings_plugins_owner_update
BEFORE UPDATE ON settings
WHEN json_type(NEW.payload_json, '$.plugins') IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'Plugin settings moved to plugin_registry; reopen with the current application');
END;
