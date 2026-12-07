//! Pattern: Command - one object per command key ([`Function`]); a new one is a new object in [`FUNCTIONS`].

use fs_interfaces::module::{Applied, Refusal};
use fs_interfaces::object::{ARG_VERSION, Command, Stamped};

use crate::door;
use crate::refusal::{not_restored, refusal};
use crate::{Packages, State};

fn done(name: &str, text: &str) -> Applied {
    let mut done = Applied::default();
    done.record = name.into();
    done.text = text.into();
    done
}

/// Pattern: Command - ONE thing a package object does.
trait Function: Sync {
    fn key(&self) -> &'static str;
    fn run(&self, on: &dyn Packages, command: &Command) -> Result<Applied, Refusal>;
}

/// `package.install` and `package.update`: the same work.
struct Place {
    key: &'static str,
    text: &'static str,
}

impl Function for Place {
    fn key(&self) -> &'static str {
        self.key
    }

    fn run(&self, on: &dyn Packages, command: &Command) -> Result<Applied, Refusal> {
        let checked = door::checked(command, on.stage())?;
        on.place(&checked.order())?;
        Ok(done(checked.name().as_str(), self.text))
    }
}

/// `package.restore`, the way back of the same run. A system that already is as asked (that version, or nothing and none
/// asked) stays as it is. Only a way back that would CHANGE something needs the fact: what is asked must be what the last
/// switch replaced. Either way the fact is used up.
struct Restore;

impl Function for Restore {
    fn key(&self) -> &'static str {
        "package.restore"
    }

    fn run(&self, on: &dyn Packages, command: &Command) -> Result<Applied, Refusal> {
        let name = door::package(command)?;
        door::only(command, &[ARG_VERSION])?;
        let previous = door::version(command)?;
        let asked = previous.map_or(State::Absent, |v| State::Present(Some(v)));
        if on.state(&name)? == asked {
            if let Some(version) = previous {
                on.settle(&name, version)?;
            }
        } else {
            // what was there before is a claim of the sender: only the own fact allows to act on it
            if on.replaced(&name).as_ref() != Some(&asked) {
                return Err(not_restored());
            }
            on.go_back(&name, &asked)?;
        }
        on.keep(&name, None)?;
        Ok(done(name.as_str(), "restored"))
    }
}

/// `package.uninstall`.
struct Uninstall;

impl Function for Uninstall {
    fn key(&self) -> &'static str {
        "package.uninstall"
    }

    fn run(&self, on: &dyn Packages, command: &Command) -> Result<Applied, Refusal> {
        let name = door::package(command)?;
        door::only(command, &[])?;
        on.remove(&name)?;
        on.keep(&name, None)?;
        Ok(done(name.as_str(), "uninstalled"))
    }
}

const FUNCTIONS: &[&dyn Function] = &[
    &Place {
        key: "package.install",
        text: "installed",
    },
    &Place {
        key: "package.update",
        text: "updated",
    },
    &Restore,
    &Uninstall,
];

fn function(key: &str) -> Option<&'static dyn Function> {
    FUNCTIONS.iter().copied().find(|f| f.key() == key)
}

/// Whether the command `key` is a package command served here.
#[must_use]
pub fn serves(key: &str) -> bool {
    function(key).is_some()
}

pub(crate) fn apply(on: &dyn Packages, command: &Command) -> Result<Applied, Refusal> {
    let key = &command.what.command;
    function(key)
        .ok_or_else(|| refusal("unsupported", 501, key))?
        .run(on, command)
}

/// Runs the package command `sent` on `on`. Who may send it was asked before.
///
/// # Errors
/// The refusal of the door, of the way back or of the format; `unsupported` for another key.
pub fn run(on: &dyn Packages, sent: &Stamped) -> Result<Applied, Refusal> {
    apply(on, sent.command())
}
