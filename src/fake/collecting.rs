//! Pattern: Facade - ONE object that takes transactions as the rules see it: they note, commit and look at what is left.

use fs_kernel_catalogs::software::{PackageName, Version};
use fs_kernel_interfaces::module::{Applied, Connection, Context, Refusal};
use fs_kernel_interfaces::object::{ARG_DIGEST, ARG_TRANSACTION, ARG_VERSION};
use fs_kernel_signing::Digest;

use super::Subject;
use super::run::{Run, who};
use crate::{Bounds, State};

/// A [`Subject`] that takes transactions.
pub trait Collecting: Subject {
    /// From now on `switched` more packages are switched, the one after fails and changes nothing, and a run of several
    /// ends there. Everything later works again.
    fn fail_after(&self, switched: usize);

    /// What waits under `digest` is taken from the stage.
    fn unstage(&self, digest: &Digest);
}

pub(super) const NAMES: [&str; 4] = ["sample", "sample-b", "sample-c", "sample-d"];
pub(super) const WIDE: Bounds = Bounds {
    packages: 3,
    open: 2,
    seconds: 600,
};

pub(super) type Case = Run<dyn Collecting>;
pub(super) type Make<'a> = &'a dyn Fn(Bounds) -> Box<dyn Collecting>;

pub(super) fn package(name: &str) -> PackageName {
    PackageName::new(name).expect("a plain name")
}

/// Notes `name` `version` under `under`.
pub(super) fn note(
    run: &Case,
    from: Option<&Connection>,
    under: &str,
    name: &str,
    version: Version,
) -> (Digest, Result<Applied, Refusal>) {
    note_as(run, &who(from), under, name, version)
}

/// [`note`] from the sender `who`.
pub(super) fn note_as(
    run: &Case,
    who: &Context,
    under: &str,
    name: &str,
    version: Version,
) -> (Digest, Result<Applied, Refusal>) {
    let digest = run.subject.offer(&package(name), version);
    let version = version.to_string();
    let args = [
        (ARG_VERSION, version.as_str()),
        (ARG_DIGEST, digest.as_str()),
        (ARG_TRANSACTION, under),
    ];
    let told = run.send_as(who, name, "package.update", &args);
    (digest, told)
}

pub(super) fn commit(
    run: &Case,
    from: Option<&Connection>,
    under: &str,
) -> Result<Applied, Refusal> {
    run.send_on(from, under, "package.commit", &[])
}

pub(super) fn state(run: &Case, name: &str) -> Option<State> {
    run.subject.packages().state(&package(name)).ok()
}

pub(super) fn fact(run: &Case, name: &str) -> Option<State> {
    run.subject.packages().replaced(&package(name))
}

pub(super) fn nothing(run: &Case) -> bool {
    NAMES.iter().all(|n| state(run, n) == Some(State::Absent))
}
