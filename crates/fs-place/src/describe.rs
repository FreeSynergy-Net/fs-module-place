//! The description of a place: what a generated frontend is told (ADR 0066).
//!
//! Pattern: Registry entry (`DescribesType`) – [`LocationType`] is the owner's one description of `Location`; others ask the
//! owner, they never copy it. The file `catalog/types.bin` is `type_registry().catalog_file()`. Append only.

use fs_types::{BasicType, DescribesType, FieldDescription, TypeDescription, TypeRegistry};

use crate::PlaceField;

/// The name of the type in the catalog.
pub const LOCATION: &str = "Location";

/// The module that owns it (ADR 0050).
pub const PROGRAM: &str = "fs-place";

/// A named place as a data type.
pub struct LocationType;

impl DescribesType for LocationType {
    fn describe() -> TypeDescription {
        let field = |f: PlaceField, basic| {
            FieldDescription::new(f.as_str(), basic).label(&format!("place.{}", f.as_str()))
        };
        TypeDescription::new(LOCATION, PROGRAM, "RFC 8984 Location + AS2 Place", "place")
            .field(field(PlaceField::Name, BasicType::Text).required())
            .field(field(PlaceField::Address, BasicType::Address))
            .field(field(PlaceField::Coordinates, BasicType::Place))
            .field(field(PlaceField::Radius, BasicType::Whole))
            .field(field(PlaceField::Origin, BasicType::Link))
            .field(field(PlaceField::Attribution, BasicType::Text))
            .field(field(PlaceField::License, BasicType::Text))
    }
}

/// The types this module owns.
///
/// # Panics
/// Never in practice: the description validates (a test holds it).
#[must_use]
pub fn type_registry() -> TypeRegistry {
    let mut registry = TypeRegistry::new();
    registry
        .register::<LocationType>()
        .expect("the description of the location validates");
    registry
}
