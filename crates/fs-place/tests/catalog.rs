//! `catalog/types.bin` is what the code says, and `catalog/commands.json` keeps the kit rows of `fs-module`.
//!
//! Pattern: Golden file test (`FS_BLESS=1` renews the file) and Contract test.

use std::path::PathBuf;

use fs_interfaces::function_sets::FunctionSets;
use fs_module::{
    CommandKind, check_kind_names, check_kind_objects, check_sets, read_commands, read_kinds,
};
use fs_place::{LOCATION, type_registry};
use fs_types::TypeRegistry;

const COMMANDS: &str = include_str!("../../../catalog/commands.json");

#[test]
fn the_type_file_is_what_the_code_writes() {
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../catalog/types.bin");
    let bytes = type_registry().catalog_file();
    if std::env::var_os("FS_BLESS").is_some() {
        std::fs::write(&file, &bytes).unwrap();
    }
    let on_disk =
        std::fs::read(&file).expect("catalog/types.bin is missing: FS_BLESS=1 creates it");
    assert!(on_disk == bytes, "catalog/types.bin differs from the code");
    let read = TypeRegistry::from_catalog_file(&on_disk).unwrap();
    assert_eq!(read.get(LOCATION), type_registry().get(LOCATION));
}

#[test]
fn the_place_kind_keeps_the_kit_rows() {
    let kinds = read_kinds(COMMANDS).unwrap();
    let commands = read_commands(COMMANDS, |_| CommandKind::Record).unwrap();
    let types = type_registry();
    let field_of = |object: &str, field: &str| {
        let t = types.get(object)?;
        t.fields.iter().find(|f| f.name == field).cloned()
    };
    assert_eq!(kinds.len(), 1);
    assert_eq!(check_kind_names(&kinds, field_of), []);
    assert_eq!(check_kind_objects(&kinds, &types), []);
    assert_eq!(check_sets(&kinds, &commands, &FunctionSets::shipped()), []);
}

#[test]
fn every_parameter_of_a_write_is_a_field_or_the_id() {
    let types = type_registry();
    let location = types.get(LOCATION).unwrap();
    let commands = read_commands(COMMANDS, |_| CommandKind::Record).unwrap();
    for c in commands.iter().filter(|c| c.object.is_some()) {
        for p in &c.params {
            assert!(
                p.name == "id" || location.find_field(&p.name).is_some(),
                "{}: {}",
                c.key,
                p.name
            );
        }
    }
}
