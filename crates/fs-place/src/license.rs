//! The licence of data taken from outside.
//!
//! Pattern: Value object over the `spdx` crate (Adapter): an SPDX licence expression; a licence without an id is written
//! `LicenseRef-…` (the rule of SPDX itself).

use fs_types::TypeProblem;

use crate::{PlaceField, PlaceProblem};

/// Longest expression, in bytes.
const MAX: usize = 1024;

/// Pattern: Value Object – a checked SPDX expression, kept as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct License(String);

impl License {
    /// The expression that was typed.
    ///
    /// # Errors
    /// `empty`, `too-long`, `not-in-list` (not an SPDX expression).
    pub fn parse(typed: &str) -> Result<Self, PlaceProblem> {
        let no = |p| PlaceProblem::Value(PlaceField::License, p);
        let t = typed.trim();
        if t.is_empty() {
            return Err(no(TypeProblem::Empty));
        }
        if t.len() > MAX {
            return Err(no(TypeProblem::TooLong));
        }
        spdx::Expression::parse(t).map_err(|_| no(TypeProblem::NotInList))?;
        Ok(Self(t.to_owned()))
    }

    /// The expression as text, for the outer edge.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
