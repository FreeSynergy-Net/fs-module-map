//! `catalog/types.bin` is the type catalog of the module in the wire form of `types.capnp`: the file equals what the code
//! writes, and reads back. `FS_BLESS=1 cargo test -p fs-map-service --test catalog_file` renews the file.
//!
//! Pattern: Golden file test (as the workflow module).

use std::path::PathBuf;

use fs_map_service::{
    MAP, OFFLINE_REGION, PLACES_LAYER, TILES_LAYER, read_type_catalog, type_catalog_bytes,
    type_registry,
};

const NAMES: [&str; 4] = [MAP, TILES_LAYER, PLACES_LAYER, OFFLINE_REGION];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn the_file_is_what_the_code_writes_and_reads_back() {
    let file = root().join("catalog/types.bin");
    let bytes = type_catalog_bytes();
    if std::env::var_os("FS_BLESS").is_some() {
        std::fs::write(&file, &bytes).expect("catalog/types.bin is written");
    }
    let on_disk =
        std::fs::read(&file).expect("catalog/types.bin is missing: FS_BLESS=1 creates it");
    assert_eq!(
        on_disk, bytes,
        "catalog/types.bin differs from the catalog of the code: FS_BLESS=1 renews it"
    );
    let registry = read_type_catalog(&on_disk).expect("the file reads");
    assert_eq!(registry.len(), NAMES.len());
    for name in NAMES {
        assert!(registry.get(name).is_some(), "{name} is in the catalog");
    }
}

#[test]
fn a_damaged_file_is_refused() {
    let bytes = type_catalog_bytes();
    assert!(read_type_catalog(&bytes[..bytes.len() / 2]).is_err());
    assert!(read_type_catalog(&[]).is_err());
}

#[test]
fn every_label_and_choice_of_the_catalog_has_words_in_both_languages() {
    let registry = type_registry();
    for language in ["en", "de"] {
        let text = std::fs::read_to_string(root().join(format!("texts/{language}.mf2")))
            .expect("the texts file");
        let keys: Vec<&str> = text
            .lines()
            .filter_map(|l| l.split_once(" = ").map(|(k, _)| k))
            .collect();
        for name in NAMES {
            let description = registry.get(name).expect("registered");
            for field in &description.fields {
                assert!(
                    keys.contains(&field.label.as_str()),
                    "no {language} words for {}",
                    field.label
                );
            }
        }
    }
}
