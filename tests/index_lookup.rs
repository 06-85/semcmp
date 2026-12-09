use std::cmp::Ordering;

use semcmp::VersionIndex;

#[test]
fn insert_is_idempotent() {
    let mut index = VersionIndex::new();
    let first = index.insert("1.2.3").expect("valid").clone();
    let second = index.insert("1.2.3").expect("valid").clone();
    assert_eq!(first, second);
    assert_eq!(index.len(), 1);
}

#[test]
fn missing_keys_return_none() {
    let mut index = VersionIndex::new();
    index.insert("3.4.5").expect("valid");
    assert_eq!(index.greater("3.4.5", "3.4.6"), None);
    assert!(index.get("3.4.6").is_none());
}

#[test]
fn cached_ordering_matches_direct_comparison() {
    let mut index = VersionIndex::new();
    index.insert("1.0.0-alpha").expect("valid");
    index.insert("1.0.0").expect("valid");
    assert_eq!(index.greater("1.0.0-alpha", "1.0.0"), Some(Ordering::Less));
}
