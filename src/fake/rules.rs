//! Pattern: Template Method - a fixed list of rules, run against every [`Packages`] object ([`conformance`]).

use fs_kernel_catalogs::software::{PackageName, Version};
use fs_kernel_signing::Digest;

use super::run::{ONE, OTHER, Run, TWO, there};
use crate::{Packages, State};

/// ONE object under test with its world, fresh for every rule: nothing is installed under the names the run uses.
pub trait Subject {
    /// The object.
    fn packages(&self) -> &dyn Packages;

    /// Puts a file of this format that holds `name` `version` on the stage the object asks, and returns its hash. A
    /// switch to it goes through.
    fn offer(&self, name: &PackageName, version: Version) -> Digest;

    /// The next switch fails and changes nothing.
    fn fail_next_switch(&self);

    /// From now on the fact cannot be kept. `false`: keeping cannot fail for this object (it is in memory).
    fn jam_keeping(&self) -> bool;

    /// From now on a removal says it went well and does nothing. `false`: this object takes away itself, so there is no
    /// other program whose word it could believe.
    fn ignore_removals(&self) -> bool;
}

/// The result of a run; empty `failures` means conformant.
#[derive(Debug, Default)]
pub struct Report {
    /// Rules that failed.
    pub failures: Vec<String>,
    /// How many checks ran.
    pub checked: usize,
    /// Rules that do not apply to the object.
    pub skipped: Vec<String>,
}

impl Report {
    pub(super) fn check(&mut self, holds: bool, rule: &str) {
        self.checked += 1;
        if !holds {
            self.failures.push(rule.to_owned());
        }
    }
}

fn switching(run: &Run, report: &mut Report) {
    report.check(
        run.is(&State::Absent),
        "a fresh subject has nothing installed",
    );
    report.check(
        run.place(ONE) && run.is(&there(ONE)),
        "a first install goes through",
    );
    report.check(
        run.fact() == Some(State::Absent),
        "after a first install the fact is: nothing was there",
    );
    report.check(
        run.place(TWO) && run.is(&there(TWO)),
        "an update goes through",
    );
    report.check(
        run.fact() == Some(there(ONE)),
        "after an update the fact is what was there before",
    );
}

fn failed_switch(run: &Run, report: &mut Report) {
    run.place(ONE);
    run.subject.fail_next_switch();
    report.check(!run.place(TWO), "a switch that fails is told");
    report.check(
        run.is(&there(ONE)),
        "the failed switch of the subject changes nothing",
    );
    report.check(
        run.fact() == Some(State::Absent),
        "a failed switch that changed nothing leaves the earlier fact",
    );
}

fn gate(run: &Run, report: &mut Report) {
    run.place(ONE);
    run.place(TWO);
    report.check(!run.restore(None), "none after an update is refused");
    report.check(
        !run.restore(Some(OTHER)),
        "a version that was not replaced is refused",
    );
    report.check(
        run.is(&there(TWO)) && run.went_back() == 0,
        "a refused way back never reaches the object",
    );
    let back = run.restore(Some(ONE));
    report.check(
        run.is(&there(if back { ONE } else { TWO })),
        "the way back to what was replaced goes there or changes nothing",
    );
}

fn without_fact(run: &Run, report: &mut Report) {
    run.place(ONE);
    let dropped = run.subject.packages().keep(&run.name, None).is_ok();
    report.check(
        dropped && run.fact().is_none(),
        "keeping none drops the fact",
    );
    report.check(
        !run.restore(None) && run.is(&there(ONE)) && run.went_back() == 0,
        "without a fact nothing is taken away",
    );
}

fn as_asked(run: &Run, report: &mut Report) {
    report.check(run.restore(None), "nothing there and none asked is ok");
    report.check(
        !run.restore(Some(ONE)),
        "a version out of nothing is refused",
    );
    run.place(ONE);
    report.check(
        run.restore(Some(ONE)) && run.is(&there(ONE)) && run.went_back() == 0,
        "the active version asked is ok and nothing moves",
    );
    report.check(
        run.fact().is_none() && !run.restore(None) && run.is(&there(ONE)),
        "that way back used the fact up",
    );
}

fn first_install_back(run: &Run, report: &mut Report) {
    run.place(ONE);
    report.check(
        run.restore(None) && run.is(&State::Absent),
        "after a first install the way back takes it away",
    );
    report.check(run.fact().is_none(), "the way back used the fact up");
    report.check(run.restore(None), "asked again it is ok: nothing is there");
}

fn uninstalling(run: &Run, report: &mut Report) {
    run.place(ONE);
    report.check(
        run.send("package.uninstall", &[]).is_ok() && run.is(&State::Absent),
        "uninstall takes it away",
    );
    report.check(run.fact().is_none(), "uninstall drops the fact");
    report.check(
        run.send("package.uninstall", &[]).is_err(),
        "uninstalling what is not there is told",
    );
}

fn jammed_first(run: &Run, report: &mut Report) {
    if !run.subject.jam_keeping() {
        report
            .skipped
            .push("a fact that cannot be kept stops a first install".into());
        return;
    }
    report.check(
        !run.place(ONE) && run.is(&State::Absent),
        "a fact that cannot be kept stops a first install before the switch",
    );
}

fn jammed_update(run: &Run, report: &mut Report) {
    run.place(ONE);
    if !run.subject.jam_keeping() {
        report
            .skipped
            .push("a fact that cannot be kept stops an update".into());
        return;
    }
    report.check(
        !run.place(TWO) && run.is(&there(ONE)),
        "a fact that cannot be kept stops an update before the switch",
    );
}

fn removal_that_does_nothing(run: &Run, report: &mut Report) {
    run.place(ONE);
    if !run.subject.ignore_removals() {
        report
            .skipped
            .push("a removal that does nothing is told".into());
        return;
    }
    report.check(
        !run.restore(None) && run.is(&there(ONE)),
        "a way back whose removal did nothing is told",
    );
    report.check(
        run.fact() == Some(State::Absent),
        "a way back whose removal did nothing leaves the fact",
    );
    report.check(
        run.send("package.uninstall", &[]).is_err() && run.is(&there(ONE)),
        "an uninstall that did nothing is told",
    );
    report.check(
        run.fact() == Some(State::Absent),
        "an uninstall that did nothing leaves the fact",
    );
}

const RULES: &[fn(&Run, &mut Report)] = &[
    switching,
    failed_switch,
    gate,
    without_fact,
    as_asked,
    first_install_back,
    uninstalling,
    removal_that_does_nothing,
    jammed_first,
    jammed_update,
];

/// Runs every rule against a fresh subject of `make`.
///
/// # Panics
/// Never: the name the run uses is a package name.
#[must_use]
pub fn conformance(make: &dyn Fn() -> Box<dyn Subject>) -> Report {
    let mut report = Report::default();
    for rule in RULES {
        let run = Run::new(make());
        rule(&run, &mut report);
    }
    report
}
