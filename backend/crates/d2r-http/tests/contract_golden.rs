//! The API contract (`openapi.yaml`, copied byte for byte from `doc/technical/` into
//! `backend/testdata/`) is validated by the API golden files
//! (`backend/testdata/golden/api/<language>/`): each exchange (request, HTTP status, Content-Type,
//! body) complies with the operation of its method and path, and each operation of the
//! contract is exercised by at least one golden file.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use d2r_core::language::Language;
use d2r_http::contract::Contract;
use serde_json::Value;

/// Folder `backend/testdata/`.
fn testdata() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

fn contract() -> Contract {
    let yaml = std::fs::read_to_string(testdata().join("openapi.yaml")).unwrap();
    Contract::parse(&yaml).unwrap()
}

/// The golden exchanges, with their path relative to `testdata/golden/api/`.
fn golden_exchanges() -> Vec<(String, Value)> {
    let mut exchanges = Vec::new();
    for language in Language::ALL.map(Language::key) {
        let folder = testdata().join("golden/api").join(language);
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = format!("{language}/{}", path.file_name().unwrap().to_string_lossy());
            let exchange = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            exchanges.push((name, exchange));
        }
    }
    exchanges.sort_by(|a, b| a.0.cmp(&b.0));
    exchanges
}

#[test]
fn golden_exchanges_respect_the_contract() {
    let contract = contract();
    let exchanges = golden_exchanges();
    // 173 exchanges in each language
    assert_eq!(exchanges.len(), 173 * Language::ALL.len());
    let failures: Vec<String> = exchanges
        .iter()
        .filter_map(|(name, exchange)| {
            let errors = contract.check(exchange).unwrap();
            (!errors.is_empty()).then(|| format!("{name}:\n  {}", errors.join("\n  ")))
        })
        .collect();
    assert!(
        failures.is_empty(),
        "golden files outside the contract:\n{}",
        failures.join("\n")
    );
}

#[test]
fn every_operation_is_exercised_by_a_golden_file() {
    let contract = contract();
    let exercised: BTreeSet<String> = golden_exchanges()
        .iter()
        .filter_map(|(_, exchange)| contract.operation_of(exchange))
        .collect();
    assert_eq!(contract.operations().len(), 40);
    assert_eq!(exercised, contract.operations());
}
