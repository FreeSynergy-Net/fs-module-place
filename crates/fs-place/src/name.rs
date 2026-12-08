//! The name of a place and the words a search looks for in it.
//!
//! Pattern: Value object, checked by the rule of `fs_types::Location::with_name` (one line), so name and search term are
//! normalised the same way.

use fs_types::Location;

use crate::{PlaceField, PlaceProblem};

fn one_line(typed: &str) -> Result<String, PlaceProblem> {
    let location = Location::new()
        .with_name(typed)
        .map_err(|p| PlaceProblem::Value(PlaceField::Name, p))?;
    location
        .name()
        .map(str::to_owned)
        .ok_or(PlaceProblem::NoName)
}

/// Pattern: Value Object – the name of a place: one line, at most 1024 characters, never empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaceName(String);

impl PlaceName {
    /// The name that was typed.
    ///
    /// # Errors
    /// `NoName` for nothing, or the broken rule of a one-line text.
    pub fn parse(typed: &str) -> Result<Self, PlaceProblem> {
        one_line(typed).map(Self)
    }

    /// The name as text, for the outer edge.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value Object – a part of a name to look for; capital letters do not matter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchTerm(String);

impl SearchTerm {
    /// The term that was typed.
    ///
    /// # Errors
    /// As [`PlaceName::parse`]: an empty term is no search.
    pub fn parse(typed: &str) -> Result<Self, PlaceProblem> {
        one_line(typed).map(Self)
    }

    /// The term in the form the sort name of the store has (lower case).
    pub(crate) fn key(&self) -> String {
        self.0.to_lowercase()
    }
}
