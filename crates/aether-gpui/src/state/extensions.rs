use serde_json::Value;

/// Imported actions are drafts: existing actions stay intact and each imported
/// action gets a fresh identity before explicit review can enable it.
pub fn new_action_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    format!(
        "action-{}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}
pub fn import_actions(current: &[Value], bytes: &[u8]) -> Result<Vec<Value>, String> {
    if bytes.len() > 4 * 1024 * 1024 {
        return Err("Extension import exceeds 4 MiB".into());
    }
    let source: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let incoming = source
        .as_array()
        .or_else(|| {
            source
                .get("contextMenuExtensions")
                .and_then(Value::as_array)
        })
        .ok_or("Expected an array of extension actions")?;
    let mut actions = current.to_vec();
    for value in incoming {
        let mut action = value
            .as_object()
            .cloned()
            .ok_or("Extension must be an object")?;
        action.insert("id".into(), new_action_id().into());
        action.insert("enabled".into(), false.into());
        action.insert("pendingReview".into(), true.into());
        action.insert("confirmExecution".into(), true.into());
        actions.push(Value::Object(action));
    }
    let mut settings = aether_core::Settings::default();
    settings
        .set("contextMenuExtensions", Value::Array(actions.clone()))
        .map_err(|e| e.to_string())?;
    Ok(actions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn importing_actions_never_enables_commands_or_replaces_existing_ids() {
        let original = json!({"id":"a","label":"Existing","enabled":true,"actionType":"shell","command":"echo existing"});
        let source = br#"[{"id":"a","label":"Imported","enabled":true,"actionType":"shell","command":"echo imported"}]"#;
        let imported = import_actions(std::slice::from_ref(&original), source).unwrap();
        assert_eq!(imported.len(), 2);
        assert_eq!(imported[0], original);
        assert_ne!(imported[1]["id"], "a");
        assert_eq!(imported[1]["enabled"], false);
        assert_eq!(imported[1]["pendingReview"], true);
    }
    #[test]
    fn invalid_import_is_rejected_as_one_draft() {
        assert!(import_actions(&[], br#"[{"label":"Bad","enabled":true,"actionType":"url","urlTemplate":"file:///private"}]"#).is_err());
    }
}
