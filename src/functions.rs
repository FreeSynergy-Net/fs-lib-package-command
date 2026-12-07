//! Pattern: Command - one object per command key ([`Function`]); a new one is a new object in [`FUNCTIONS`].

use fs_interfaces::module::{Applied, Refusal};
use fs_interfaces::object::{ARG_VERSION, Command, Stamped};

use crate::refusal::{not_restored, refusal};
use crate::transaction::Item;
use crate::{Connection, Packages, State, Transactions, commit, door};

fn done(name: &str, text: &str) -> Applied {
    let mut done = Applied::default();
    done.record = name.into();
    done.text = text.into();
    done
}

/// The transactions of the object and the connection the command came over: without both there is no transaction.
fn collecting<'a>(
    on: &'a dyn Packages,
    from: Option<&'a Connection>,
) -> Result<(&'a Transactions, &'a Connection), Refusal> {
    let open = on
        .transactions()
        .ok_or_else(|| refusal("unsupported", 501, "transaction"))?;
    let from = from.ok_or_else(|| refusal("refused", 403, "no-connection"))?;
    Ok((open, from))
}

/// Pattern: Command - ONE thing a package object does.
trait Function: Sync {
    fn key(&self) -> &'static str;
    fn run(
        &self,
        on: &dyn Packages,
        from: Option<&Connection>,
        command: &Command,
    ) -> Result<Applied, Refusal>;
}

/// `package.install` and `package.update`: the same work. With a transaction the package is only noted.
struct Place {
    key: &'static str,
    text: &'static str,
}

impl Function for Place {
    fn key(&self) -> &'static str {
        self.key
    }

    fn run(
        &self,
        on: &dyn Packages,
        from: Option<&Connection>,
        command: &Command,
    ) -> Result<Applied, Refusal> {
        let checked = door::checked(command, on.stage())?;
        let name = checked.name().as_str();
        let Some(transaction) = door::transaction(command)? else {
            on.place(&checked.order())?;
            return Ok(done(name, self.text));
        };
        let (open, from) = collecting(on, from)?;
        on.look(&checked.order())?;
        let item = Item {
            record: name.to_owned(),
            command: command.clone(),
            held: checked.held(),
        };
        open.note(transaction, from, item)?;
        Ok(done(name, "noted"))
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

    fn run(
        &self,
        on: &dyn Packages,
        _: Option<&Connection>,
        command: &Command,
    ) -> Result<Applied, Refusal> {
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

    fn run(
        &self,
        on: &dyn Packages,
        _: Option<&Connection>,
        command: &Command,
    ) -> Result<Applied, Refusal> {
        let name = door::package(command)?;
        door::only(command, &[])?;
        on.remove(&name)?;
        on.keep(&name, None)?;
        Ok(done(name.as_str(), "uninstalled"))
    }
}

/// `package.commit`: everything noted under the record, in one run. A commit uses the name up, whatever its answer;
/// a command with an argument is not taken as one.
struct Commit;

impl Function for Commit {
    fn key(&self) -> &'static str {
        "package.commit"
    }

    fn run(
        &self,
        on: &dyn Packages,
        from: Option<&Connection>,
        command: &Command,
    ) -> Result<Applied, Refusal> {
        let name = door::committed(command)?;
        // a misspelled commit is no commit: it leaves the name as it is
        door::only(command, &[])?;
        let (open, from) = collecting(on, from)?;
        let items = open.take(name, from)?;
        Ok(done(name, &commit::all(on, &items)?))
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
    &Commit,
];

fn function(key: &str) -> Option<&'static dyn Function> {
    FUNCTIONS.iter().copied().find(|f| f.key() == key)
}

/// Whether the command `key` is a package command served here.
#[must_use]
pub fn serves(key: &str) -> bool {
    function(key).is_some()
}

pub(crate) fn apply(
    on: &dyn Packages,
    from: Option<&Connection>,
    command: &Command,
) -> Result<Applied, Refusal> {
    let key = &command.what.command;
    function(key)
        .ok_or_else(|| refusal("unsupported", 501, key))?
        .run(on, from, command)
}

/// Runs the package command `sent` on `on`, without a connection: whatever belongs to a transaction is refused. Who may
/// send it was asked before.
///
/// # Errors
/// The refusal of the door, of the way back or of the format; `unsupported` for another key.
pub fn run(on: &dyn Packages, sent: &Stamped) -> Result<Applied, Refusal> {
    apply(on, None, sent.command())
}

/// [`run`] for a command that came over the living connection `from`: it may note into a transaction and commit it.
///
/// # Errors
/// As [`run`], and the refusals of a transaction.
pub fn run_on(on: &dyn Packages, from: &Connection, sent: &Stamped) -> Result<Applied, Refusal> {
    apply(on, Some(from), sent.command())
}
