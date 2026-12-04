mod support;
use aether_core::{CancelToken, CollectionId, Location, PathRecord};

#[test]
fn raw_local_path_roundtrips_and_display_is_not_authority() {
    let path = std::env::temp_dir().join(support::non_unicode_name("raw-", 0xff));
    let mut record = PathRecord::from_path(&path);
    record.display = "/different".into();
    assert_eq!(record.to_path().unwrap(), path);
    let value = serde_json::to_value(Location::Local(path.clone())).unwrap();
    assert_eq!(
        serde_json::from_value::<Location>(value).unwrap(),
        Location::Local(path)
    );
}

#[test]
fn cancel_clone_is_shared_and_idempotent() {
    let token = CancelToken::new();
    let other = token.clone();
    token.cancel();
    token.cancel();
    assert!(other.is_cancelled());
    assert!(other.check().is_err());
}

#[test]
fn collection_is_not_local_path() {
    assert!(
        Location::Collection(CollectionId::Favorites)
            .local_path()
            .is_err()
    );
}
