//! Pattern: Template Method - the steps ONE format fills ([`Packages`]); the rules around them are in this crate.

use fs_kernel_catalogs::software::{PackageName, Version};
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::Presence;
use fs_kernel_signing::{Stage, Staged};

use crate::{Launch, Origin, Running, Transactions};

/// What is there under a package name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// Not installed.
    Absent,
    /// Installed; `None` when its version cannot be named (not one of ours, or several are there).
    Present(Option<Version>),
}

impl State {
    /// What this answers to `package.state`. Installed without one version that can be named is unknown, never absent.
    #[must_use]
    pub fn presence(&self) -> Presence {
        match self {
            Self::Absent => Presence::Absent,
            Self::Present(version) => {
                version.map_or(Presence::Unknown, |v| Presence::present(&v.to_string()))
            }
        }
    }
}

/// An install or update that passed the door: the proof is for the hash the command named and the bytes were measured
/// against it. Only this crate makes one.
#[derive(Debug)]
pub struct Order<'a> {
    pub(crate) name: &'a PackageName,
    pub(crate) version: Version,
    pub(crate) staged: &'a Staged,
    pub(crate) source: &'a str,
}

impl<'a> Order<'a> {
    /// The package.
    #[must_use]
    pub fn name(&self) -> &'a PackageName {
        self.name
    }

    /// The version the command names.
    #[must_use]
    pub fn version(&self) -> Version {
        self.version
    }

    /// The measured bytes with their proof. Its withdrawal is the cancel.
    #[must_use]
    pub fn staged(&self) -> &'a Staged {
        self.staged
    }

    /// Where the file came from; empty when the command does not say. Bounded, no control characters.
    #[must_use]
    pub fn source(&self) -> &'a str {
        self.source
    }
}

/// Pattern: Template Method - what ONE format does for a package command.
///
/// The caller holds the package lock: two writes for one package at the same time are not guarded here.
/// A format never calls `go_back`, `remove` or `keep` itself: only the commands of this crate do, behind their rules.
/// A format proves its duties with the conformance run of this crate (feature `fake`).
pub trait Packages: Send + Sync {
    /// Where the checked bytes wait.
    fn stage(&self) -> &dyn Stage;

    /// What is there under `name`.
    ///
    /// # Errors
    /// It cannot be asked: that is never answered as [`State::Absent`].
    fn state(&self, name: &PackageName) -> Result<State, Refusal>;

    /// Whether a program of `name` runs now (`package.running`). A format that cannot say answers [`Running::Unknown`], which is
    /// the default: nothing is read as "not running" that was not looked at.
    ///
    /// # Errors
    /// It cannot be asked.
    fn running(&self, _name: &PackageName) -> Result<Running, Refusal> {
        Ok(Running::Unknown)
    }

    /// Where the installed package `name` came from (`package.origin`). A format that cannot say answers [`Origin::Unknown`], which is
    /// the default: an implementor that says nothing never matches anything.
    ///
    /// # Errors
    /// It cannot be asked.
    fn origin(&self, _name: &PackageName) -> Result<Origin, Refusal> {
        Ok(Origin::Unknown)
    }

    /// The program of the installed package `name` that a person may start, found by the system among the package's own files; `None`:
    /// nothing to start, or this format cannot say. Never built from anything a caller names.
    ///
    /// # Errors
    /// It cannot be asked.
    fn launchable(&self, _name: &PackageName) -> Result<Option<Launch>, Refusal> {
        Ok(None)
    }

    /// Switches to the ordered version AND keeps what it replaces as the fact of the way back. When the fact cannot be
    /// kept, nothing is switched; a switch that fails and changes nothing leaves the earlier fact.
    ///
    /// # Errors
    /// The refusal of the format; `cancelled` when the staged file was withdrawn.
    fn place(&self, order: &Order<'_>) -> Result<(), Refusal>;

    /// Where this object notes the packages of a transaction; `None`: it takes none.
    fn transactions(&self) -> Option<&Transactions> {
        None
    }

    /// Looks at the ordered file without changing anything: it holds what the command names. Asked when a package is
    /// noted and again for every item before a commit switches the first one.
    ///
    /// # Errors
    /// It is not what was ordered, or cannot be read.
    fn look(&self, _order: &Order<'_>) -> Result<(), Refusal> {
        Ok(())
    }

    /// Switches all `orders` in ONE run of the system, keeping the fact of each as [`Packages::place`] does. `None`:
    /// this object cannot, and they are placed one by one. Whether all arrived and what is put back is decided by the
    /// commit, not here.
    fn place_together(&self, _orders: &[Order<'_>]) -> Option<Result<(), Refusal>> {
        None
    }

    /// Makes the system `to`. Called only after the rule of the way back allowed it.
    ///
    /// # Errors
    /// The format cannot go there.
    fn go_back(&self, name: &PackageName, to: &State) -> Result<(), Refusal>;

    /// A way back asks for the version that is active already: what the format keeps beside it is put in order.
    ///
    /// # Errors
    /// That could not be done.
    fn settle(&self, _name: &PackageName, _version: Version) -> Result<(), Refusal> {
        Ok(())
    }

    /// Takes the package away; the person's data is never touched.
    ///
    /// # Errors
    /// `not-installed`, or the refusal of the format.
    fn remove(&self, name: &PackageName) -> Result<(), Refusal>;

    /// The fact of the way back: what the last switch replaced; `None`: nothing is known, so there is no way back.
    fn replaced(&self, name: &PackageName) -> Option<State>;

    /// Keeps the fact; `None` drops it.
    ///
    /// # Errors
    /// It could not be written.
    fn keep(&self, name: &PackageName, fact: Option<State>) -> Result<(), Refusal>;
}
