//! The typed tables `place_*` (fs-objects v5).
//!
//! Pattern: Value Object (const table specifications). The tables of step 1 are FROZEN: a column added later is a new
//! `Step::Sql(ALTER TABLE …)`, nullable and last in a NEW constant (the DDL of step 1 is its fingerprint).

use fs_objects::v5::spec::{
    Col,
    Logical::{FreeText, Int, Iri, Real, Ref, Text},
    Table,
};
use fs_objects::v5::{Domain, Step};

/// One place. The four edges are derived from coordinates and radius on every write.
pub(crate) const RECORD: Table = Table {
    name: "place_record",
    cols: &[
        Col::req("id", Ref),
        Col::req("name", FreeText),
        Col::opt("address_full", FreeText),
        Col::opt("address_country", Text),
        Col::opt("coordinates", Text),
        Col::opt("radius", Int),
        Col::opt("origin", Iri),
        Col::opt("attribution", Text),
        Col::opt("license", Text),
        Col::derived("west", Real, true),
        Col::derived("south", Real, true),
        Col::derived("east", Real, true),
        Col::derived("north", Real, true),
    ],
    constraints: &[
        "PRIMARY KEY (id)",
        "FOREIGN KEY (id) REFERENCES objects(id) ON DELETE CASCADE",
    ],
    indexes: &[],
};

/// The components of a postal address, in their order.
pub(crate) const ADDRESS: Table = Table {
    name: "place_address",
    cols: &[
        Col::req("place", Ref),
        Col::req("seq", Int),
        Col::req("kind", Text),
        Col::req("value", FreeText),
    ],
    constraints: &[
        "PRIMARY KEY (place, seq)",
        "FOREIGN KEY (place) REFERENCES place_record(id) ON DELETE CASCADE",
    ],
    indexes: &[],
};

const TABLES: &[Table] = &[RECORD, ADDRESS];

/// The table family of the module in a v5 store.
pub const DOMAIN: Domain = Domain::new(
    "place",
    "named places (RFC 8984 Location, AS2 Place)",
    TABLES,
    &[Step::Create(TABLES)],
);
