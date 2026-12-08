//! The record of a place.
//!
//! Pattern: Decorator by composition – [`PlaceRecord`] extends `fs_types::Location` (RFC 8984 4.2.5) with the radius and the
//! provenance of a place, and narrows it: a name is required, and a part the module does not hold is refused.

use fs_types::{Address, AddressKind, BasicValue, Location};

use crate::{Bounds, PlaceField, PlaceName, PlaceProblem, Position, Provenance, Radius};

/// Pattern: Decorator – a valid place. It cannot be built in a broken state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaceRecord {
    name: PlaceName,
    location: Location,
    radius: Option<Radius>,
    provenance: Provenance,
}

impl PlaceRecord {
    /// A place with its name and nothing else.
    ///
    /// # Errors
    /// The broken rule of the name (cannot happen for a parsed [`PlaceName`] unless `Location` gets stricter).
    pub fn new(name: PlaceName) -> Result<Self, PlaceProblem> {
        let location = Location::new()
            .with_name(name.as_str())
            .map_err(|p| PlaceProblem::Value(PlaceField::Name, p))?;
        Ok(Self {
            name,
            location,
            radius: None,
            provenance: Provenance::new(),
        })
    }

    /// The place a `Location` from outside says. Name, address and coordinates are taken.
    ///
    /// # Errors
    /// `NoName`; `NotStored` for `relativeTo` (it belongs to an event), a description, location types, a time zone or links.
    pub fn from_location(location: &Location) -> Result<Self, PlaceProblem> {
        let extra = [
            (location.relative_to().is_some(), PlaceField::RelativeTo),
            (location.description().is_some(), PlaceField::Description),
            (
                location.location_types().next().is_some(),
                PlaceField::LocationTypes,
            ),
            (location.time_zone().is_some(), PlaceField::TimeZone),
            (!location.links().is_empty(), PlaceField::Links),
        ];
        if let Some((_, field)) = extra.iter().find(|(there, _)| *there) {
            return Err(PlaceProblem::NotStored(*field));
        }
        let name = PlaceName::parse(location.name().unwrap_or_default())?;
        let position = location.coordinates().map(|p| Position::new(*p, None));
        Ok(Self::new(name)?
            .with_address(location.address().cloned())
            .with_position(position))
    }

    /// With another name.
    ///
    /// # Errors
    /// As [`PlaceRecord::new`].
    pub fn renamed(self, name: PlaceName) -> Result<Self, PlaceProblem> {
        let location = self
            .location
            .with_name(name.as_str())
            .map_err(|p| PlaceProblem::Value(PlaceField::Name, p))?;
        Ok(Self {
            name,
            location,
            ..self
        })
    }

    /// With a postal address (`None` removes it).
    #[must_use]
    pub fn with_address(self, address: Option<Address>) -> Self {
        Self {
            location: self.location.with_address(address),
            ..self
        }
    }

    /// With coordinates and radius (`None` removes both).
    #[must_use]
    pub fn with_position(self, position: Option<Position>) -> Self {
        Self {
            location: self.location.with_coordinates(position.map(|p| *p.point())),
            radius: position.and_then(|p| p.radius()),
            ..self
        }
    }

    /// With where it was taken from.
    #[must_use]
    pub fn with_provenance(self, provenance: Provenance) -> Self {
        Self { provenance, ..self }
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &PlaceName {
        &self.name
    }

    /// The JSCalendar location this place extends.
    #[must_use]
    pub fn location(&self) -> &Location {
        &self.location
    }

    /// Coordinates and radius, if known.
    #[must_use]
    pub fn position(&self) -> Option<Position> {
        self.location
            .coordinates()
            .map(|p| Position::new(*p, self.radius))
    }

    /// The box around it, derived from the position; nobody writes it.
    #[must_use]
    pub fn bounds(&self) -> Option<Bounds> {
        self.position().map(|p| Bounds::around(&p))
    }

    /// Where it was taken from.
    #[must_use]
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }

    /// Every field in its canonical text, `None` when empty: what the history of a change compares.
    pub(crate) fn field_texts(&self) -> [(PlaceField, Option<String>); 7] {
        let point = self.location.coordinates();
        [
            (PlaceField::Name, Some(self.name.as_str().to_owned())),
            (
                PlaceField::Address,
                self.location.address().map(address_text),
            ),
            (
                PlaceField::Coordinates,
                point.map(fs_types::GeoPoint::to_geo_uri),
            ),
            (
                PlaceField::Radius,
                self.radius.map(|r| r.metres().to_string()),
            ),
            (
                PlaceField::Origin,
                self.provenance.origin().map(BasicValue::canonical),
            ),
            (
                PlaceField::Attribution,
                self.provenance.attribution().map(ToString::to_string),
            ),
            (
                PlaceField::License,
                self.provenance.license().map(|l| l.as_str().to_owned()),
            ),
        ]
    }
}

/// The `full` text to keep: none when the components alone give the very same address back.
pub(crate) fn full_of(address: &Address) -> Option<String> {
    let parts: Vec<(AddressKind, &str)> = address
        .components()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str()))
        .collect();
    let from_parts = Address::new(&parts, address.country_code(), "");
    (from_parts.ok().as_ref() != Some(address)).then(|| address.display())
}

/// The whole address as one text, so that no change of it is missed: a line per component (kind and value, in order),
/// one for the country code, and `full` last. Tabs and line ends separate: no component can hold them.
fn address_text(address: &Address) -> String {
    let mut out = String::new();
    for (kind, value) in address.components() {
        out.extend(["part\t", kind.as_str(), "\t", value, "\n"]);
    }
    out.extend(["country\t", address.country_code()]);
    if let Some(full) = full_of(address) {
        out.extend(["\nfull\t", &full]);
    }
    out
}
