//! Pattern: Strategy - a format whose packages the SYSTEM keeps ([`SystemFormat`]); [`Native`] holds the rules around it.
//! Pure rules: this file touches no file and starts no program, the format does.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use fs_kernel_catalogs::software::{PackageName, Version};
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_signing::Stage;

use crate::refusal::{cancelled, failed, not_restored, refusal};
use crate::{Bounds, Launch, Order, Origin, Packages, Running, State, Transactions};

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

    /// Whether a program of the installed package `name` runs now; the default cannot say.
    ///
    /// # Errors
    /// The system cannot be asked.
    fn running(&self, _name: &PackageName) -> Result<Running, Refusal> {
        Ok(Running::Unknown)
    }

    /// Where the installed package `name` came from; the default cannot say.
    ///
    /// # Errors
    /// The system cannot be asked.
    fn origin(&self, _name: &PackageName) -> Result<Origin, Refusal> {
        Ok(Origin::Unknown)
    }

    /// The program of the installed package `name` a person may start; the default finds none.
    ///
    /// # Errors
    /// The system cannot be asked.
    fn launchable(&self, _name: &PackageName) -> Result<Option<Launch>, Refusal> {
        Ok(None)
    }

    /// How this system installs several files in ONE run; `None`: it cannot.
    fn together(&self) -> Option<&dyn Together> {
        None
    }
}

/// Pattern: Strategy - one run of the package manager for several files.
pub trait Together {
    /// Installs the files, named as [`Prepared::operand`] names them.
    ///
    /// # Errors
    /// The package manager did not do it.
    fn install(&self, files: &[&OsStr]) -> Result<(), Refusal>;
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

    /// What the package manager is given for this file in a run of [`Together`].
    fn operand(&self) -> Option<&OsStr> {
        None
    }
}

/// The [`Packages`] of a system format.
///
/// The fact of the way back is kept in memory only: a way back belongs to the same run, and without the fact nothing is
/// ever taken away. Going back to an older version is the person's decision and never done here.
pub struct Native<F: SystemFormat> {
    format: F,
    stage: Arc<dyn Stage>,
    replaced: Mutex<BTreeMap<String, State>>,
    transactions: Option<Transactions>,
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
            transactions: None,
        }
    }

    /// The same object taking transactions within `bounds` (the numbers of its profile). Without this it takes none.
    #[must_use]
    pub fn collecting(mut self, bounds: Bounds) -> Self {
        self.transactions = Some(Transactions::new(bounds));
        self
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
            _ => Err(failed("not-as-asked")),
        }
    }

    /// The file of `order`, ready and proven to hold what the command names (M14).
    fn ready<'a>(&'a self, order: &Order<'_>) -> Result<Box<dyn Prepared + 'a>, Refusal> {
        let file = self.format.prepare(order.name(), order.staged().bytes())?;
        let (held, held_version) = file.holds()?;
        if held != order.name().as_str() || held_version != Some(order.version()) {
            return Err(refusal("refused", 403, "not-the-named-package"));
        }
        Ok(file)
    }

    fn at_once(&self, tool: &dyn Together, orders: &[Order<'_>]) -> Result<(), Refusal> {
        let files = orders
            .iter()
            .map(|o| self.ready(o))
            .collect::<Result<Vec<_>, _>>()?;
        let operands = files
            .iter()
            .map(|f| f.operand().ok_or_else(|| failed("no-operand")))
            .collect::<Result<Vec<_>, _>>()?;
        if orders.iter().any(|o| o.staged().withdrawn()) {
            return Err(cancelled());
        }
        for order in orders {
            let before = self.format.state(order.name())?;
            self.keep(order.name(), Some(before))?;
        }
        tool.install(&operands)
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

    fn running(&self, name: &PackageName) -> Result<Running, Refusal> {
        self.format.running(name)
    }

    fn origin(&self, name: &PackageName) -> Result<Origin, Refusal> {
        self.format.origin(name)
    }

    fn launchable(&self, name: &PackageName) -> Result<Option<Launch>, Refusal> {
        self.format.launchable(name)
    }

    /// The file must hold what the command names BEFORE the package manager sees it, and the system must be at that
    /// version AFTER a run that said it went well.
    fn place(&self, order: &Order<'_>) -> Result<(), Refusal> {
        let (name, version, staged) = (order.name(), order.version(), order.staged());
        let file = self.ready(order)?;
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
                _ => Err(failed("not-as-asked")),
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

    fn transactions(&self) -> Option<&Transactions> {
        self.transactions.as_ref()
    }

    fn look(&self, order: &Order<'_>) -> Result<(), Refusal> {
        self.ready(order).map(drop)
    }

    fn place_together(&self, orders: &[Order<'_>]) -> Option<Result<(), Refusal>> {
        let tool = self.format.together()?;
        Some(self.at_once(tool, orders))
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
