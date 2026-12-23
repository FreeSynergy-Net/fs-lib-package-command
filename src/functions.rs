//! Pattern: Command - one object per command key ([`Function`]); a new one is a new object in [`FUNCTIONS`].

use fs_kernel_interfaces::module::{Applied, Context, Refusal};
use fs_kernel_interfaces::object::{ARG_VERSION, Command, PACKAGE_STATE, Presence, Stamped};

use crate::refusal::{not_restored, refusal};
use crate::transaction::Item;
use crate::{Launch, Origin, Packages, Running, State, Transactions, commit, door};

fn done(name: &str, text: &str) -> Applied {
    let mut done = Applied::default();
    done.record = name.into();
    done.text = text.into();
    done
}

/// The transactions of the object, for a sender with a living connection: without both there is no transaction. A
/// context tied to no connection carries the empty mark, which never lives.
fn collecting<'a>(on: &'a dyn Packages, who: &Context) -> Result<&'a Transactions, Refusal> {
    let open = on
        .transactions()
        .ok_or_else(|| refusal("unsupported", 501, "transaction"))?;
    if !who.link().living() {
        return Err(refusal("refused", 403, "no-connection"));
    }
    Ok(open)
}

/// Pattern: Command - ONE thing a package object does.
trait Function: Sync {
    fn key(&self) -> &'static str;
    fn run(&self, on: &dyn Packages, who: &Context, command: &Command) -> Result<Applied, Refusal>;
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

    fn run(&self, on: &dyn Packages, who: &Context, command: &Command) -> Result<Applied, Refusal> {
        let checked = door::checked(command, on.stage())?;
        let name = checked.name().as_str();
        let Some(transaction) = door::transaction(command)? else {
            on.place(&checked.order())?;
            return Ok(done(name, self.text));
        };
        let open = collecting(on, who)?;
        on.look(&checked.order())?;
        let item = Item {
            record: name.to_owned(),
            command: command.clone(),
            held: checked.held(),
        };
        open.note(transaction, who, item)?;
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

    fn run(&self, on: &dyn Packages, _: &Context, command: &Command) -> Result<Applied, Refusal> {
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

    fn run(&self, on: &dyn Packages, _: &Context, command: &Command) -> Result<Applied, Refusal> {
        let name = door::package(command)?;
        door::only(command, &[])?;
        on.remove(&name)?;
        on.keep(&name, None)?;
        Ok(done(name.as_str(), "uninstalled"))
    }
}

/// `package.state`: what is there under the record. It changes nothing; a system that cannot be asked answers unknown.
struct Ask;

impl Function for Ask {
    fn key(&self) -> &'static str {
        PACKAGE_STATE
    }

    fn run(&self, on: &dyn Packages, _: &Context, command: &Command) -> Result<Applied, Refusal> {
        let name = door::package(command)?;
        door::only(command, &[])?;
        let found = on
            .state(&name)
            .map_or(Presence::Unknown, |state| state.presence());
        Ok(done(name.as_str(), &found.reply()))
    }
}

/// `package.running`: whether a program of the package runs now. It changes nothing; what cannot be asked is unknown.
struct Use;

impl Function for Use {
    fn key(&self) -> &'static str {
        "package.running"
    }

    fn run(&self, on: &dyn Packages, _: &Context, command: &Command) -> Result<Applied, Refusal> {
        let name = door::package(command)?;
        door::only(command, &[])?;
        let found = on.running(&name).unwrap_or(Running::Unknown);
        Ok(done(name.as_str(), found.reply()))
    }
}

/// `package.origin`: where the installed package came from. It changes nothing and takes only the package, with no right beyond
/// `package.state`'s (same door); what cannot be asked, or a format that says nothing, answers `unknown`, never a guess.
struct Whence;

impl Function for Whence {
    fn key(&self) -> &'static str {
        "package.origin"
    }

    fn run(&self, on: &dyn Packages, _: &Context, command: &Command) -> Result<Applied, Refusal> {
        let name = door::package(command)?;
        door::only(command, &[])?;
        let found = on.origin(&name).unwrap_or(Origin::Unknown);
        Ok(done(name.as_str(), &found.reply()))
    }
}

/// `package.launchable`: the program of the package a person may start (`launch <path>`), or `none`. It changes nothing and takes only
/// the package; a system that cannot be asked answers `none`, never a guess.
struct Find;

impl Function for Find {
    fn key(&self) -> &'static str {
        "package.launchable"
    }

    fn run(&self, on: &dyn Packages, _: &Context, command: &Command) -> Result<Applied, Refusal> {
        let name = door::package(command)?;
        door::only(command, &[])?;
        let text = match on.launchable(&name) {
            Ok(Some(launch)) => launch.reply(),
            Ok(None) | Err(_) => Launch::NONE.to_owned(),
        };
        Ok(done(name.as_str(), &text))
    }
}

/// `package.commit`: everything noted under the record, in one run. A commit uses the name up, whatever its answer;
/// a command with an argument is not taken as one.
struct Commit;

impl Function for Commit {
    fn key(&self) -> &'static str {
        "package.commit"
    }

    fn run(&self, on: &dyn Packages, who: &Context, command: &Command) -> Result<Applied, Refusal> {
        let name = door::committed(command)?;
        // a misspelled commit is no commit: it leaves the name as it is
        door::only(command, &[])?;
        let open = collecting(on, who)?;
        let items = open.take(name, who)?;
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
    &Ask,
    &Use,
    &Find,
    &Whence,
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
    who: &Context,
    command: &Command,
) -> Result<Applied, Refusal> {
    let key = &command.what.command;
    function(key)
        .ok_or_else(|| refusal("unsupported", 501, key))?
        .run(on, who, command)
}

/// Runs the package command `sent` on `on`. Who may send it was asked before. A transaction belongs to the connection the
/// sender's context names (`Context::link`), never to anything a caller or an argument says.
///
/// # Errors
/// The refusal of the door, of the way back, of a transaction or of the format; `unsupported` for another key.
pub fn run(on: &dyn Packages, sent: &Stamped) -> Result<Applied, Refusal> {
    apply(on, sent.who(), sent.command())
}
