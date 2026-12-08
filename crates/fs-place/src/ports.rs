//! What is done with stored places.
//!
//! Pattern: Repository – [`PlaceRead`] and [`PlaceWrite`]. Neither decides rights: the caller (the door of the service) has
//! decided before it calls; `actor` is only recorded as who did it.

use std::num::NonZeroU32;

use async_trait::async_trait;
use fs_types::{ObjectId, Page, PageCursor, PersonRef, Revision};

use crate::{PlaceProblem, PlaceRecord, SearchTerm, StoreFault};

/// Pattern: Value Object – a place as the store holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredPlace {
    /// The id (`urn:uuid` v7 of the AS2 `Place`).
    pub id: ObjectId,
    /// The revision a change must name.
    pub revision: Revision,
    /// The place.
    pub record: PlaceRecord,
}

/// Pattern: Value Object – how many places one page holds; the caller says it, there is no hidden default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSize(pub NonZeroU32);

/// Pattern: Value Object – what can go wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PlaceError {
    /// No such place (or it was deleted).
    NotFound(ObjectId),
    /// Somebody wrote before: `current` is the revision now.
    Changed {
        /// The revision the place has now.
        current: Revision,
    },
    /// The input breaks a rule of a place.
    Invalid(PlaceProblem),
    /// The cursor was not given by this list.
    BadCursor,
    /// The store cannot do it now, or a row does not read back.
    Unavailable(StoreFault),
}

impl std::fmt::Display for PlaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(_) => f.write_str("not-found"),
            Self::Changed { .. } => f.write_str("changed"),
            Self::Invalid(p) => write!(f, "invalid: {p}"),
            Self::BadCursor => f.write_str("bad-cursor"),
            Self::Unavailable(fault) => write!(f, "unavailable: {fault}"),
        }
    }
}

impl std::error::Error for PlaceError {}

impl From<PlaceProblem> for PlaceError {
    fn from(p: PlaceProblem) -> Self {
        Self::Invalid(p)
    }
}

/// Pattern: Repository – reading places. Deleted places never come out.
#[async_trait]
pub trait PlaceRead: Send + Sync {
    /// One place.
    async fn get(&self, id: ObjectId) -> Result<Option<StoredPlace>, PlaceError>;

    /// All places in the order of their names, one page at a time.
    async fn list(
        &self,
        after: Option<&PageCursor>,
        size: PageSize,
    ) -> Result<Page<StoredPlace>, PlaceError>;

    /// The places whose name holds `term`, ordered and paged like [`PlaceRead::list`].
    async fn search(
        &self,
        term: &SearchTerm,
        after: Option<&PageCursor>,
        size: PageSize,
    ) -> Result<Page<StoredPlace>, PlaceError>;
}

/// Pattern: Repository – writing places.
#[async_trait]
pub trait PlaceWrite: Send + Sync {
    /// Keep a new place.
    async fn create(
        &self,
        actor: &PersonRef,
        record: PlaceRecord,
    ) -> Result<StoredPlace, PlaceError>;

    /// Replace the place `id`, which must still be at `expected`.
    async fn update(
        &self,
        actor: &PersonRef,
        id: ObjectId,
        expected: Revision,
        record: PlaceRecord,
    ) -> Result<StoredPlace, PlaceError>;

    /// Delete the place `id` at `expected`: into the trash of the store.
    async fn delete(
        &self,
        actor: &PersonRef,
        id: ObjectId,
        expected: Revision,
    ) -> Result<(), PlaceError>;

    /// Forget what the living place `id` was before: its whole history goes, the place and its revision stay. The
    /// forgetting itself leaves no entry, so `actor` is not recorded.
    async fn forget_history(&self, actor: &PersonRef, id: ObjectId) -> Result<(), PlaceError>;

    /// The period run: remove for good what has been in the trash long enough, with its history. The number removed.
    async fn forget_expired(&self, actor: &PersonRef) -> Result<usize, PlaceError>;
}
