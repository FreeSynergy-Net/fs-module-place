//! Where a place is and how big it is.
//!
//! Pattern: Value object – a radius cannot exist without coordinates ([`Position`] holds both).

use fs_types::{GeoPoint, TypeProblem};

use crate::{PlaceField, PlaceProblem};

/// Pattern: Value Object – the size of a place in whole metres (AS2 `radius`, `units = "m"`). It is not the uncertainty of a
/// measurement (`geo:` `u=`), which stays on the point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Radius(u32);

impl Radius {
    /// A radius of `metres`.
    #[must_use]
    pub fn from_metres(metres: u32) -> Self {
        Self(metres)
    }

    /// The radius that was typed: digits only.
    ///
    /// # Errors
    /// `bad-number` for anything else (also a sign or a fraction).
    pub fn parse(typed: &str) -> Result<Self, PlaceProblem> {
        let t = typed.trim();
        let bad = PlaceProblem::Value(PlaceField::Radius, TypeProblem::BadNumber);
        if !t.bytes().all(|b| b.is_ascii_digit()) {
            return Err(bad);
        }
        t.parse().map(Self).map_err(|_| bad)
    }

    /// The metres, for the outer edge and for calculating.
    #[must_use]
    pub fn metres(self) -> u32 {
        self.0
    }
}

/// Pattern: Value Object – coordinates, with the radius if one is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    point: GeoPoint,
    radius: Option<Radius>,
}

impl Position {
    /// A position.
    #[must_use]
    pub fn new(point: GeoPoint, radius: Option<Radius>) -> Self {
        Self { point, radius }
    }

    /// The position two separate inputs say: none, or coordinates with an optional radius.
    ///
    /// # Errors
    /// [`PlaceProblem::RadiusWithoutCoordinates`].
    pub fn from_parts(
        point: Option<GeoPoint>,
        radius: Option<Radius>,
    ) -> Result<Option<Self>, PlaceProblem> {
        match (point, radius) {
            (Some(point), radius) => Ok(Some(Self::new(point, radius))),
            (None, None) => Ok(None),
            (None, Some(_)) => Err(PlaceProblem::RadiusWithoutCoordinates),
        }
    }

    /// The coordinates.
    #[must_use]
    pub fn point(&self) -> &GeoPoint {
        &self.point
    }

    /// The radius.
    #[must_use]
    pub fn radius(&self) -> Option<Radius> {
        self.radius
    }
}
