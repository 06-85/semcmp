use std::cmp::Ordering;

use semcmp::{Version, VersionIndex};

fn parse(text: &str) -> Version {
    Version::parse(text).expect("expected a valid version")
}

fn ordered_chain(chain: &[&str]) {
    for pair in chain.windows(2) {
        assert_eq!(
            parse(pair[0]).cmp(&parse(pair[1])),
            Ordering::Less,
            "{} should sort before {}",
            pair[0],
            pair[1]
        );
    }
}

#[test]
fn numeric_fields_compare_as_numbers() {
    ordered_chain(&["1.2.3", "1.10.0", "2.0.0", "10.0.0"]);
}

#[test]
fn release_outranks_prerelease() {
    assert_eq!(parse("2.0.0").cmp(&parse("2.0.0-rc.1")), Ordering::Greater);
    assert!(parse("2.0.0-rc.1").is_prerelease());
    assert!(!parse("2.0.0").is_prerelease());
}

#[test]
fn prerelease_identifiers_follow_semver() {
    ordered_chain(&[
        "1.0.0-alpha",
        "1.0.0-alpha.1",
        "1.0.0-alpha.beta",
        "1.0.0-beta",
        "1.0.0-beta.2",
        "1.0.0-beta.11",
        "1.0.0-rc.1",
        "1.0.0",
    ]);
}

#[test]
fn build_metadata_does_not_affect_order() {
    assert_eq!(parse("1.0.0+alpha"), parse("1.0.0+beta"));
    assert_eq!(parse("1.0.0").cmp(&parse("1.0.0+build.9")), Ordering::Equal);
}

#[test]
fn rejects_malformed_input() {
    for bad in ["", "1.2", "1.2.3.4", "01.2.3", "1.2.3-01", "1.2.3-", "1.2.3+"] {
        assert!(Version::parse(bad).is_err(), "{bad} should not parse");
    }
    let error = Version::parse("1.2").expect_err("missing patch");
    assert_eq!(error.reason(), "missing numeric field");
}

#[test]
fn display_round_trips() {
    for text in ["1.2.3", "1.2.3-rc.1", "1.2.3-rc.1+build.7"] {
        assert_eq!(parse(text).to_string(), text);
    }
}

#[test]
fn index_caches_parsed_versions() {
    let mut index = VersionIndex::new();
    index.insert("1.2.3").expect("valid");
    index.insert("1.10.0").expect("valid");
    assert_eq!(index.len(), 2);
    assert_eq!(index.greater("1.2.3", "1.10.0"), Some(Ordering::Less));
    assert!(index.get("9.9.9").is_none());
}
