//! Where a place was taken from.
//!
//! Pattern: Value object (Builder-style) – all parts empty means the person made the place.

use fs_types::{Link, ObjectName};

use crate::License;

/// Pattern: Value Object – `dcterms:source`, ccREL `attributionName` (the NAME of a shared text object, never the text) and
/// `dcterms:license`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Provenance {
    origin: Option<Link>,
    attribution: Option<ObjectName>,
    license: Option<License>,
}

impl Provenance {
    /// Made by the person: nothing to say.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// With the IRI of the outside feature.
    #[must_use]
    pub fn with_origin(self, origin: Option<Link>) -> Self {
        Self { origin, ..self }
    }

    /// With the name of the attribution text.
    #[must_use]
    pub fn with_attribution(self, attribution: Option<ObjectName>) -> Self {
        Self {
            attribution,
            ..self
        }
    }

    /// With the licence.
    #[must_use]
    pub fn with_license(self, license: Option<License>) -> Self {
        Self { license, ..self }
    }

    /// The outside feature.
    #[must_use]
    pub fn origin(&self) -> Option<&Link> {
        self.origin.as_ref()
    }

    /// The name of the attribution text.
    #[must_use]
    pub fn attribution(&self) -> Option<&ObjectName> {
        self.attribution.as_ref()
    }

    /// The licence.
    #[must_use]
    pub fn license(&self) -> Option<&License> {
        self.license.as_ref()
    }
}
