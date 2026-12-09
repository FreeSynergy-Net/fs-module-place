//! `fs-place`: the place module of FreeSynergy. A named place is kept once; everybody else refers to its id.
//!
//! Pattern: Repository – the ports [`PlaceRead`] and [`PlaceWrite`] over the adapter [`StorePlaces`]. The record
//! [`PlaceRecord`] extends `fs_types::Location` by composition (Decorator): the JSCalendar location plus the radius and the
//! provenance of a place. Every rule of a place stands in the record and its parts; the store only stores.
//!
//! Not here: rights (the door of the service decides them), maps and area search, mentions.

mod bounds;
mod describe;
mod fault;
mod license;
mod name;
mod ports;
mod position;
mod problem;
mod provenance;
mod record;
mod rows;
mod store;
mod tables;

pub use bounds::Bounds;
pub use describe::{LOCATION, LocationType, PROGRAM, type_registry};
pub use fault::{FaultCode, LocalDetail, StoreFault};
pub use license::License;
pub use name::{PlaceName, SearchTerm};
pub use ports::{PageSize, PlaceError, PlaceRead, PlaceWrite, StoredPlace};
pub use position::{Position, Radius};
pub use problem::{PlaceField, PlaceProblem};
pub use provenance::Provenance;
pub use record::PlaceRecord;
pub use store::StorePlaces;
pub use tables::DOMAIN;
