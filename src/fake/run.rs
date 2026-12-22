//! Pattern: Facade - ONE object under test as the rules see it ([`Run`]): they send commands and look at what is left.

use std::sync::atomic::{AtomicUsize, Ordering};

use fs_kernel_catalogs::software::{PackageName, Version};
use fs_kernel_interfaces::module::{Actor, Applied, Caller, Connection, Context, Refusal};
use fs_kernel_interfaces::object::{
    ARG_DIGEST, ARG_VERSION, CheckedName, Command, CommandKey, KindName,
};
use fs_kernel_interfaces::owner::fake::sample;
use fs_kernel_signing::Stage;

use super::Subject;
use crate::functions::apply;
use crate::{Order, Packages, State, Transactions};

/// Pattern: Observer - what someone else does to the system around the switches of a command.
pub(super) trait Meanwhile: Sync {
    /// Just before `on` is asked to switch.
    fn before_switch(&self, _on: &dyn Packages) {}

    /// Just after a switch of `on` that said it went well.
    fn after_switch(&self, _on: &dyn Packages) {}
}

/// Nobody else is there.
struct Alone;

impl Meanwhile for Alone {}

/// Counts the ways back that really reach the object and lets [`Meanwhile`] act around a switch.
struct Spy<'a> {
    of: &'a dyn Packages,
    went_back: &'a AtomicUsize,
    meanwhile: &'a dyn Meanwhile,
}

impl Packages for Spy<'_> {
    fn stage(&self) -> &dyn Stage {
        self.of.stage()
    }
    fn state(&self, name: &PackageName) -> Result<State, Refusal> {
        self.of.state(name)
    }
    fn place(&self, order: &Order<'_>) -> Result<(), Refusal> {
        self.meanwhile.before_switch(self.of);
        self.of.place(order)?;
        self.meanwhile.after_switch(self.of);
        Ok(())
    }
    fn transactions(&self) -> Option<&Transactions> {
        self.of.transactions()
    }
    fn look(&self, order: &Order<'_>) -> Result<(), Refusal> {
        self.of.look(order)
    }
    fn place_together(&self, orders: &[Order<'_>]) -> Option<Result<(), Refusal>> {
        self.meanwhile.before_switch(self.of);
        let at_once = self.of.place_together(orders);
        if matches!(at_once, Some(Ok(()))) {
            self.meanwhile.after_switch(self.of);
        }
        at_once
    }
    fn go_back(&self, name: &PackageName, to: &State) -> Result<(), Refusal> {
        self.went_back.fetch_add(1, Ordering::SeqCst);
        self.of.go_back(name, to)
    }
    fn settle(&self, name: &PackageName, version: Version) -> Result<(), Refusal> {
        self.of.settle(name, version)
    }
    fn remove(&self, name: &PackageName) -> Result<(), Refusal> {
        self.of.remove(name)
    }
    fn replaced(&self, name: &PackageName) -> Option<State> {
        self.of.replaced(name)
    }
    fn keep(&self, name: &PackageName, fact: Option<State>) -> Result<(), Refusal> {
        self.of.keep(name, fact)
    }
}

/// The system's answer for every seat of these rules.
pub(super) fn caller() -> Caller {
    Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    }
}

/// The context of the sample person, over `from`; without one it carries the empty mark.
/// A command of the kind `Package`: the activity (`Update`, `Question`) and the command key (`package.update`).
///
/// # Panics
/// When `key` is no command key: a test names its keys correctly.
#[must_use]
pub fn command(activity: &str, key: &str) -> Command {
    let kind = KindName::parse("Package").expect("Package is a kind name");
    Command::new(
        kind,
        activity,
        &CommandKey::parse(key).expect("a command key"),
    )
}

pub(super) fn who(from: Option<&Connection>) -> Context {
    let who = Context::from_connection(caller(), Actor::Person, sample());
    match from {
        Some(connection) => who.over(connection),
        None => who,
    }
}

pub(super) const ONE: Version = Version::new(1, 0, 0);
pub(super) const TWO: Version = Version::new(2, 0, 0);
pub(super) const OTHER: Version = Version::new(0, 9, 0);

pub(super) fn there(version: Version) -> State {
    State::Present(Some(version))
}

pub(super) struct Run<S: Subject + ?Sized = dyn Subject> {
    pub(super) subject: Box<S>,
    pub(super) name: PackageName,
    went_back: AtomicUsize,
}

impl<S: Subject + ?Sized> Run<S> {
    pub(super) fn new(subject: Box<S>) -> Self {
        Self {
            subject,
            name: PackageName::new("sample").expect("a plain name"),
            went_back: AtomicUsize::new(0),
        }
    }

    pub(super) fn send(&self, key: &str, args: &[(&str, &str)]) -> Result<Applied, Refusal> {
        self.send_on(None, self.name.as_str(), key, args)
    }

    /// `key` for the record `record`, over the connection `from`.
    pub(super) fn send_on(
        &self,
        from: Option<&Connection>,
        record: &str,
        key: &str,
        args: &[(&str, &str)],
    ) -> Result<Applied, Refusal> {
        self.send_as(&who(from), record, key, args)
    }

    /// `key` for the record `record`, from the sender `who`.
    pub(super) fn send_as(
        &self,
        who: &Context,
        record: &str,
        key: &str,
        args: &[(&str, &str)],
    ) -> Result<Applied, Refusal> {
        self.send_while(&Alone, who, record, key, args)
    }

    /// [`Self::send_as`] while someone else acts on the system.
    pub(super) fn send_while(
        &self,
        meanwhile: &dyn Meanwhile,
        who: &Context,
        record: &str,
        key: &str,
        args: &[(&str, &str)],
    ) -> Result<Applied, Refusal> {
        let mut command = command("Update", key).on(record);
        for (path, text) in args {
            command = command.arg(path, text);
        }
        let spy = Spy {
            of: self.subject.packages(),
            went_back: &self.went_back,
            meanwhile,
        };
        apply(&spy, who, &command)
    }

    pub(super) fn place(&self, version: Version) -> bool {
        let digest = self.subject.offer(&self.name, version);
        let version = version.to_string();
        let args = [
            (ARG_VERSION, version.as_str()),
            (ARG_DIGEST, digest.as_str()),
        ];
        self.send("package.update", &args).is_ok()
    }

    pub(super) fn restore(&self, previous: Option<Version>) -> bool {
        let text = previous.map(|v| v.to_string());
        let args: Vec<_> = text.iter().map(|v| (ARG_VERSION, v.as_str())).collect();
        self.send("package.restore", &args).is_ok()
    }

    pub(super) fn is(&self, state: &State) -> bool {
        self.subject.packages().state(&self.name).as_ref() == Ok(state)
    }

    pub(super) fn fact(&self) -> Option<State> {
        self.subject.packages().replaced(&self.name)
    }

    pub(super) fn went_back(&self) -> usize {
        self.went_back.load(Ordering::SeqCst)
    }
}
