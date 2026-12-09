//! Why the store cannot do something.
//!
//! Pattern: Value Object – a code that may leave the process, and the engine's own words that may not (ADR 0057).

use fs_objects::v5::Error as StoreError;

/// How a damaged row begins in the words of `fs_objects::v5`.
const DAMAGED: &str = "damaged row";

/// Pattern: Value Object – which kind of failure of the store it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FaultCode {
    /// The engine or the file cannot do it now.
    Engine,
    /// A row does not read back as a place.
    DamagedRow,
    /// The file belongs to another program, or its steps are not the ones of this module.
    ForeignStore,
    /// The file was written by a newer version.
    NewerStore,
}

impl FaultCode {
    /// The code as the wire writes it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Engine => "engine",
            Self::DamagedRow => "damaged-row",
            Self::ForeignStore => "foreign-store",
            Self::NewerStore => "newer-store",
        }
    }
}

/// Pattern: Value Object – the engine's words (they can hold paths and SQL), for a log on this machine only: no
/// `Display`, and `Debug` does not show them.
#[derive(Clone, PartialEq, Eq)]
pub struct LocalDetail(String);

impl LocalDetail {
    /// The words, to be written into a local log and nowhere else.
    #[must_use]
    pub fn for_local_log(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for LocalDetail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LocalDetail(..)")
    }
}

/// Pattern: Value Object – a failure of the store: the code, and the detail that stays here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreFault {
    code: FaultCode,
    detail: LocalDetail,
}

impl StoreFault {
    /// The fault a failure of the store layer is.
    pub(crate) fn of(error: &StoreError) -> Self {
        let words = error.to_string();
        let code = match error {
            StoreError::SecondDomain { .. } | StoreError::StepMismatch { .. } => {
                FaultCode::ForeignStore
            }
            StoreError::Newer { .. } => FaultCode::NewerStore,
            StoreError::Unavailable(why) if why.starts_with(DAMAGED) => FaultCode::DamagedRow,
            _ => FaultCode::Engine,
        };
        Self {
            code,
            detail: LocalDetail(words),
        }
    }

    /// A row of this module that does not read back.
    pub(crate) fn damaged_row() -> Self {
        Self {
            code: FaultCode::DamagedRow,
            detail: LocalDetail(format!("{DAMAGED}: place")),
        }
    }

    /// The code.
    #[must_use]
    pub fn code(&self) -> FaultCode {
        self.code
    }

    /// The engine's words, for a local log.
    #[must_use]
    pub fn detail(&self) -> &LocalDetail {
        &self.detail
    }
}

impl std::fmt::Display for StoreFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code.as_str())
    }
}
