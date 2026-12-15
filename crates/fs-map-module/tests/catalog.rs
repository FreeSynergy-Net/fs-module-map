//! The files of `catalog/` agree with the contract and with the words: the forms are forms of the catalog of forms, every label
//! of a command has words in both languages, and the arguments a command takes are the parameters of the file.
//!
//! Pattern: Contract test - the files are the declaration, `fs_kernel_interfaces` the contract.

use std::collections::BTreeSet;

use fs_kernel_interfaces::forms::find_key;
use serde_json::Value;

const COMMANDS: &str = include_str!("../../../catalog/commands.json");
const FORMS: &str = include_str!("../../../catalog/forms.json");
const EN: &str = include_str!("../../../texts/en.mf2");
const DE: &str = include_str!("../../../texts/de.mf2");

fn commands() -> Vec<Value> {
    let root: Value = serde_json::from_str(COMMANDS).unwrap();
    root["commands"].as_array().unwrap().clone()
}

#[test]
fn the_forms_are_forms_of_the_contract_and_map_their_required_channels() {
    let forms: Value = serde_json::from_str(FORMS).unwrap();
    for f in forms.as_array().unwrap() {
        let key = format!(
            "{}@{}",
            f["name"].as_str().unwrap(),
            f["version"].as_str().unwrap()
        );
        let form = find_key(&key).unwrap_or_else(|| panic!("{key} is no form of the catalog"));
        for name in f["map"].as_object().unwrap().keys() {
            assert!(
                form.channel(name).is_some(),
                "{key}: `{name}` is no channel"
            );
        }
        for c in form.required() {
            assert!(
                f["map"].get(&c.name).is_some(),
                "{key}: `{}` is not mapped",
                c.name
            );
        }
    }
}

fn ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter(|l| !l.starts_with(['#', ' ', '\t']) && !l.trim().is_empty())
        .filter_map(|l| l.split_once(" = "))
        .inspect(|(id, word)| assert!(!word.trim().is_empty(), "empty text for {id}"))
        .map(|(id, _)| id.to_owned())
        .collect()
}

#[test]
fn every_label_of_the_commands_and_the_columns_has_words_in_both_languages() {
    let mut labels = BTreeSet::from([
        "map".to_owned(),
        "map.updated".to_owned(),
        "map.layers".to_owned(),
    ]);
    for c in commands() {
        labels.extend(c["label"].as_str().map(str::to_owned));
        for p in c["params"].as_array().unwrap() {
            for key in ["group", "hint", "label"] {
                labels.extend(p[key].as_str().map(str::to_owned));
            }
        }
    }
    for (language, text) in [("en", EN), ("de", DE)] {
        let words = ids(text);
        assert_eq!(
            labels.difference(&words).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "{language}: missing"
        );
    }
}

#[test]
fn the_arguments_a_command_takes_are_the_parameters_of_the_file() {
    let names = |k: &str| -> Vec<String> {
        let c = commands()
            .into_iter()
            .find(|c| c["capability"] == k)
            .unwrap();
        c["params"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["path"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(names("map.list"), ["cursor", "limit"]);
    assert_eq!(names("map.get"), ["id"]);
    assert_eq!(
        names("map.create"),
        ["name", "lat", "lon", "zoom", "style", "sharing"]
    );
    assert_eq!(
        names("map.update"),
        ["id", "name", "lat", "lon", "zoom", "style", "sharing"]
    );
    assert_eq!(names("layer.remove"), ["id", "layer"]);
    assert_eq!(names("layer.move"), ["id", "layer", "position"]);
    assert_eq!(names("region.progress"), ["id", "tiles", "bytes"]);
    assert_eq!(names("region.failed"), ["id", "code"]);
    assert_eq!(
        names("region.finished"),
        ["id", "file.iri", "file.sha256", "file.media-type", "bytes"]
    );
}

#[test]
fn nothing_is_deleted_and_every_write_of_a_wish_names_the_revision() {
    let all = commands();
    assert!(
        all.iter()
            .all(|c| !c["capability"].as_str().unwrap().ends_with(".delete"))
    );
    for c in &all {
        let key = c["capability"].as_str().unwrap();
        let writes_one = matches!(
            key,
            "map.update"
                | "layer.add"
                | "layer.remove"
                | "layer.move"
                | "region.download"
                | "region.cancel"
                | "region.retry"
                | "region.remove"
        );
        assert_eq!(c["expect"] == "required", writes_one, "{key}");
    }
}
