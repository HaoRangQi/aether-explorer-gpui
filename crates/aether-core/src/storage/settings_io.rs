//! Settings 公开形状与两张唯一持久行之间的映射，供普通保存和专用事务共用。
use super::{conflict, now_ms};
use crate::{AppError, Result, Settings, plugins::PluginRegistry};
use rusqlite::{Connection, Transaction, params};

pub(crate) fn load(connection: &Connection) -> Result<Settings> {
    let (revision, payload): (i64, String) = connection.query_row(
        "SELECT revision,payload_json FROM settings WHERE id=1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let registry: String = connection.query_row(
        "SELECT payload_json FROM plugin_registry WHERE id=1",
        [],
        |row| row.get(0),
    )?;
    decode(revision, &payload, Some(&registry))
}

pub(super) fn decode(revision: i64, payload: &str, registry: Option<&str>) -> Result<Settings> {
    let mut settings = Settings {
        revision: u64::try_from(revision).map_err(|_| conflict())?,
        ..Settings::default()
    };
    let payload = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(payload)?;
    if !payload.contains_key("themeBindings") {
        settings.values.remove("themeBindings");
    }
    settings.values.extend(payload);
    if let Some(registry) = registry {
        settings
            .values
            .insert("plugins".into(), serde_json::from_str(registry)?);
    }
    settings.validate()?;
    Ok(settings)
}

pub(crate) fn payload(settings: &Settings) -> Result<String> {
    let mut values = settings.values.clone();
    values.remove("plugins");
    Ok(serde_json::to_string(&values)?)
}

pub(super) fn write(
    transaction: &Transaction<'_>,
    settings: &Settings,
    expected_revision: u64,
) -> Result<()> {
    settings.validate()?;
    let revision = i64::try_from(expected_revision)
        .ok()
        .filter(|revision| *revision < i64::MAX)
        .ok_or_else(conflict)?;
    let registry = settings.values.get("plugins").cloned().unwrap_or_else(|| {
        serde_json::to_value(PluginRegistry::default()).expect("default plugin registry serializes")
    });
    if transaction.execute(
        "UPDATE settings SET revision=revision+1,payload_json=?1,updated_at_ms=?2 WHERE id=1 AND revision=?3",
        params![payload(settings)?, now_ms(), revision],
    )? != 1 {
        return Err(conflict());
    }
    if transaction.execute(
        "UPDATE plugin_registry SET payload_json=?1,updated_at_ms=?2 WHERE id=1",
        params![serde_json::to_string(&registry)?, now_ms()],
    )? != 1
    {
        return Err(AppError::internal("Plugin registry row is missing"));
    }
    Ok(())
}
