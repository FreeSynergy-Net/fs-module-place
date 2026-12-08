//! Why something is not a place.
//!
//! Pattern: Value object – a field and a code, never a sentence (ADR 0057).

use fs_types::TypeProblem;

/// Pattern: Value Object – the field (or part of `fs_types::Location`) a problem is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PlaceField {
    /// `name`.
    Name,
    /// `address`.
    Address,
    /// `coordinates`.
    Coordinates,
    /// `radius`.
    Radius,
    /// `origin`.
    Origin,
    /// `attribution`.
    Attribution,
    /// `license`.
    License,
    /// `description` (reserved, not stored yet).
    Description,
    /// `locationTypes` (reserved, not stored yet).
    LocationTypes,
    /// `timeZone` (reserved, not stored yet).
    TimeZone,
    /// `links` (reserved, not stored yet).
    Links,
    /// `relativeTo` (belongs to an event, never to a place).
    RelativeTo,
}

impl PlaceField {
    /// The field name as the type description and the wire write it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Address => "address",
            Self::Coordinates => "coordinates",
            Self::Radius => "radius",
            Self::Origin => "origin",
            Self::Attribution => "attribution",
            Self::License => "license",
            Self::Description => "description",
            Self::LocationTypes => "locationTypes",
            Self::TimeZone => "timeZone",
            Self::Links => "links",
            Self::RelativeTo => "relativeTo",
        }
    }
}

/// Pattern: Value Object – which rule of a place is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PlaceProblem {
    /// A place is chosen by its name: it needs one.
    NoName,
    /// A radius says how big the place at the coordinates is: it needs coordinates.
    RadiusWithoutCoordinates,
    /// A part this version does not hold; refused, never dropped quietly.
    NotStored(PlaceField),
    /// The value of a field breaks the rule of its basic type.
    Value(PlaceField, TypeProblem),
}

impl PlaceProblem {
    /// The field.
    #[must_use]
    pub fn field(self) -> PlaceField {
        match self {
            Self::NoName => PlaceField::Name,
            Self::RadiusWithoutCoordinates => PlaceField::Radius,
            Self::NotStored(f) | Self::Value(f, _) => f,
        }
    }

    /// The code of the broken rule.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::NoName => "empty",
            Self::RadiusWithoutCoordinates => "radius-without-coordinates",
            Self::NotStored(_) => "not-stored",
            Self::Value(_, p) => p.code(),
        }
    }
}

impl std::fmt::Display for PlaceProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.field().as_str(), self.code())
    }
}

impl std::error::Error for PlaceProblem {}
