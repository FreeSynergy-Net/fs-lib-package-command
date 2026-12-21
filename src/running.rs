//! Pattern: Value Object - whether the programs of an installed package are running right now ([`Running`]); the answer of
//! `package.running`, where the wire edge is yes, no or unknown.

/// Whether a package is in use. Only a clear no lets an update or a removal go on; unknown is never read as no.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Running {
    /// A program of the package runs.
    Yes,
    /// None of its programs runs, and the system could say so.
    No,
    /// The system cannot say (a process it may not look into, or a format that cannot be asked).
    Unknown,
}

impl Running {
    /// What this answers to `package.running`: `yes`, `no` or `unknown`.
    #[must_use]
    pub fn reply(self) -> &'static str {
        match self {
            Self::Yes => "yes",
            Self::No => "no",
            Self::Unknown => "unknown",
        }
    }
}
