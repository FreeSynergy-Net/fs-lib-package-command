//! Pattern: Strategy - a format whose packages the SYSTEM keeps ([`SystemFormat`]); [`Native`] holds the rules around it.
//! Pure rules: this file touches no file and starts no program, the format does.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use fs_interfaces::module::Refusal;
use fs_kernel_catalogs::software::{PackageName, Version};
use fs_kernel_signing::Stage;

use crate::refusal::{cancelled, not_restored, refusal};
use crate::{Order, Packages, State};

/// Pattern: Strategy - one format whose packages the system keeps.
pub trait SystemFormat: Send + Sync {
    /// What the system has under exactly this name.
    ///
    /// # Errors
    /// The system cannot be asked: that is never answered as [`State::Absent`].
    fn state(&self, name: &PackageName) -> Result<State, Refusal>;

    /// Makes `bytes` ready to be installed (a file the package manager can read). Nothing of the system changes.
    ///
    /// # Errors
    /// That could not be done.
    fn prepare<'a>(
        &'a self,
        name: &PackageName,
        bytes: &[u8],
    ) -> Result<Box<dyn Prepared + 'a>, Refusal>;

    /// Takes the installed package `name` away.
    ///
    /// # Errors
    /// The package manager did not do it.
    fn remove(&self, name: &PackageName) -> Result<(), Refusal>;
}

/// Pattern: RAII guard - a file that waits; dropping the value removes it.
pub trait Prepared {
    /// Name and version INSIDE the file, read by the programs of the format itself; `None`: the version cannot be named.
    ///
    /// # Errors
    /// The file cannot be read.
    fn holds(&self) -> Result<(String, Option<Version>), Refusal>;

    /// Installs the file.
    ///
    /// # Errors
    /// The package manager did not do it.
    fn install(&self) -> Result<(), Refusal>;
}

/// The [`Packages`] of a system format.
///
/// The fact of the way back is kept in memory only: a way back belongs to the same run, and without the fact nothing is
/// ever taken away. Going back to an older version is the person's decision and never done here.
pub struct Native<F: SystemFormat> {
    format: F,
    stage: Arc<dyn Stage>,
    replaced: Mutex<BTreeMap<String, State>>,
}

impl<F: SystemFormat + std::fmt::Debug> std::fmt::Debug for Native<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Native")
            .field("format", &self.format)
            .finish_non_exhaustive()
    }
}

impl<F: SystemFormat> Native<F> {
    /// The object of `format`; `stage` is where the checked bytes of a package wait.
    #[must_use]
    pub fn new(format: F, stage: Arc<dyn Stage>) -> Self {
        Self {
            format,
            stage,
            replaced: Mutex::default(),
        }
    }

    /// The format, for what it can do beside the commands.
    #[must_use]
    pub fn format(&self) -> &F {
        &self.format
    }

    /// A removal that says it went well must have taken the package away; else it is told and the fact stays.
    fn take_away(&self, name: &PackageName) -> Result<(), Refusal> {
        self.format.remove(name)?;
        match self.format.state(name) {
            Ok(State::Absent) => Ok(()),
            _ => Err(refusal("failed", 500, "not-as-asked")),
        }
    }

    fn facts(&self) -> MutexGuard<'_, BTreeMap<String, State>> {
        self.replaced.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<F: SystemFormat> Packages for Native<F> {
    fn stage(&self) -> &dyn Stage {
        self.stage.as_ref()
    }

    fn state(&self, name: &PackageName) -> Result<State, Refusal> {
        self.format.state(name)
    }

    /// The file must hold what the command names BEFORE the package manager sees it, and the system must be at that
    /// version AFTER a run that said it went well.
    fn place(&self, order: &Order<'_>) -> Result<(), Refusal> {
        let (name, version, staged) = (order.name(), order.version(), order.staged());
        let file = self.format.prepare(name, staged.bytes())?;
        let (held, held_version) = file.holds()?;
        if held != name.as_str() || held_version != Some(version) {
            return Err(refusal("refused", 403, "not-the-named-package"));
        }
        if staged.withdrawn() {
            return Err(cancelled());
        }
        // a system that cannot be asked is not changed: nothing would say what the way back may do
        let before = self.format.state(name)?;
        let earlier = self.replaced(name);
        self.keep(name, Some(before.clone()))?;
        match file.install() {
            Ok(()) => match self.format.state(name) {
                Ok(State::Present(Some(now))) if now == version => Ok(()),
                _ => Err(refusal("failed", 500, "not-as-asked")),
            },
            Err(refused) => {
                // a run that changed nothing leaves the earlier fact; one that did, or cannot be asked about, keeps the new
                if self.format.state(name).is_ok_and(|now| now == before) {
                    self.keep(name, earlier)?;
                }
                Err(refused)
            }
        }
    }

    fn go_back(&self, name: &PackageName, to: &State) -> Result<(), Refusal> {
        match to {
            State::Absent if self.format.state(name)? == State::Absent => Ok(()),
            State::Absent => self.take_away(name),
            State::Present(_) => Err(not_restored()),
        }
    }

    /// Only a name that is installed exactly so reaches the package manager.
    fn remove(&self, name: &PackageName) -> Result<(), Refusal> {
        if self.format.state(name)? == State::Absent {
            return Err(refusal("not-found", 404, "not-installed"));
        }
        self.take_away(name)
    }

    fn replaced(&self, name: &PackageName) -> Option<State> {
        self.facts().get(name.as_str()).cloned()
    }

    fn keep(&self, name: &PackageName, fact: Option<State>) -> Result<(), Refusal> {
        match fact {
            Some(state) => self.facts().insert(name.as_str().to_owned(), state),
            None => self.facts().remove(name.as_str()),
        };
        Ok(())
    }
}
