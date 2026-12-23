//! Pattern: Conformance suite - the rows every backend that serves `package.origin` runs ([`check_package_origin`]).

use fs_kernel_interfaces::object::{OsBackend, Stamped};

use crate::Origin;

/// What the backend under test is asked. Each command is `package.origin` for one record; the CALLER planted the answers in the system
/// behind the backend.
#[derive(Debug)]
#[non_exhaustive]
pub struct OriginCase<'a> {
    /// A name whose package carries a signature the system can read.
    pub has_key: &'a Stamped,
    /// A name whose package the system says came from a repository.
    pub has_repo: &'a Stamped,
    /// A name the system cannot be asked about (its program fails).
    pub unreadable: &'a Stamped,
    /// A name the format says nothing about (the default answer).
    pub says_nothing: &'a Stamped,
    /// The `has_key` name again, with an argument added.
    pub argued: &'a Stamped,
}

impl<'a> OriginCase<'a> {
    /// The case.
    #[must_use]
    pub fn new(
        has_key: &'a Stamped,
        has_repo: &'a Stamped,
        unreadable: &'a Stamped,
        says_nothing: &'a Stamped,
        argued: &'a Stamped,
    ) -> Self {
        Self {
            has_key,
            has_repo,
            unreadable,
            says_nothing,
            argued,
        }
    }
}

async fn answered(backend: &dyn OsBackend, about: &Stamped) -> Option<Origin> {
    backend
        .run(about)
        .await
        .ok()
        .map(|applied| Origin::from_reply(&applied.text))
}

/// The broken rows; empty means conformant.
pub async fn check_package_origin(
    backend: &dyn OsBackend,
    case: OriginCase<'_>,
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    if !backend.serves("package.origin") {
        broken.push("PO1 the backend says it serves package.origin");
    }
    match answered(backend, case.has_key).await {
        Some(Origin::Known { signatures, .. }) if !signatures.is_empty() => {}
        _ => broken.push("PO2 a package with a readable signature is known with it"),
    }
    match answered(backend, case.has_repo).await {
        Some(Origin::Known { repo: Some(_), .. }) => {}
        _ => broken.push("PO3 a package with a repository is known with it"),
    }
    if answered(backend, case.unreadable).await != Some(Origin::Unknown) {
        broken
            .push("PO4 a system that cannot be asked answers unknown, never a refusal or a guess");
    }
    if answered(backend, case.says_nothing).await != Some(Origin::Unknown) {
        broken.push("PO5 a format that says nothing answers unknown");
    }
    if backend.run(case.argued).await.is_ok() {
        broken.push("PO6 an argument is refused");
    }
    broken
}
