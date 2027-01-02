//! pubrel against the test vectors in `testdata/`, which
//! `tools/vectors/generate.py` makes from sources independent of it. A
//! program has no library for a test in `tests/` to call, so they run here.
#![allow(clippy::unwrap_used)]

use semver::VersionReq;
use serde_json::Value;

use crate::manifest::{self, Kind};
use crate::version::{self, Version};
use crate::{published, record};

fn vectors(file: &str, list: &str) -> Vec<Value> {
    let path = format!("{}/testdata/{file}", env!("CARGO_MANIFEST_DIR"));
    let all: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = all[list].as_array().unwrap().clone();
    assert!(!cases.is_empty(), "{file} has no {list}");
    for case in &cases {
        assert!(case["source"].is_string(), "{case} names no source");
    }
    cases
}

// covers: version::parse
#[test]
fn the_release_versions_of_the_semver_grammar_parse_and_nothing_else() {
    for case in vectors("versions.json", "texts") {
        let parsed = version::parse(case["text"].as_str().unwrap()).ok();
        let expected = case["release"].as_array().map(|parts| {
            let part = |i: usize| parts[i].as_str().unwrap().parse().unwrap();
            Version::new(part(0), part(1), part(2))
        });
        assert_eq!(parsed, expected, "{case}");
    }
}

// covers: version::next
#[test]
fn each_set_of_changes_bumps_what_semver_and_cargo_say() {
    for case in vectors("versions.json", "bumps") {
        let previous = version::parse(case["previous"].as_str().unwrap()).unwrap();
        let categories: Vec<&str> = case["categories"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c.as_str().unwrap())
            .collect();
        let next = version::next(Some(previous.clone()), previous.clone(), &categories).unwrap();
        assert_eq!(next.to_string(), case["next"], "{case}");
        // Cargo's own resolver rule agrees on who takes the release unasked.
        let caret = VersionReq::parse(&format!("^{previous}")).unwrap();
        assert_eq!(caret.matches(&next), case["compatible"], "{case}");
    }
}

// covers: manifest::read
#[test]
fn a_manifest_states_the_version_another_reader_finds() {
    for case in vectors("files.json", "manifests") {
        let kind = Kind::parse(case["kind"].as_str().unwrap()).unwrap();
        let read = manifest::read(case["text"].as_str().unwrap(), kind).ok();
        assert_eq!(
            read.map(|v| v.to_string()).as_deref(),
            case["version"].as_str(),
            "{case}"
        );
    }
}

// covers: record::change
#[test]
fn a_change_file_says_what_another_reader_finds() {
    for case in vectors("files.json", "changes") {
        let read = record::change(case["text"].as_str().unwrap(), "change.json").unwrap();
        assert_eq!(read.category, case["category"], "{case}");
        assert_eq!(read.change, case["change"], "{case}");
    }
}

// covers: record::locked
#[test]
fn a_lock_gives_each_slug_the_identifier_another_reader_finds() {
    for case in vectors("files.json", "locks") {
        for (slug, cid) in case["cids"].as_object().unwrap() {
            let locked = record::locked(case["text"].as_str(), slug);
            assert_eq!(locked.as_deref(), cid.as_str(), "{slug} in {case}");
        }
    }
}

// covers: published::claim_content, published::kind_and_purpose
#[test]
fn an_object_encoded_elsewhere_reads_as_what_it_states() {
    for case in vectors("files.json", "objects") {
        let hex = case["hex"].as_str().unwrap();
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        let content = published::claim_content(&bytes);
        assert_eq!(content.as_deref(), case["content"].as_str(), "{case}");
        let (kind, purpose) = published::kind_and_purpose(&bytes).unzip();
        assert_eq!(kind.as_deref(), case["kind"].as_str(), "{case}");
        let purpose = purpose.flatten();
        assert_eq!(purpose.as_deref(), case["purpose"].as_str(), "{case}");
    }
}
