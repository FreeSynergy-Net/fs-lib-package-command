//! Pattern: Template Method - rules of a transaction for what happens between its notes and its answer, run by
//! [`super::transaction_conformance`].

use std::sync::atomic::{AtomicBool, Ordering};

use fs_kernel_interfaces::module::{Applied, Connection, Refusal};
use fs_kernel_interfaces::object::{ARG_DIGEST, ARG_VERSION, Keyed};
use fs_kernel_signing::Digest;

use super::Report;
use super::collecting::{Case, Make, NAMES, WIDE, commit, fact, note, nothing, package, state};
use super::run::{Meanwhile, ONE, OTHER, Run, command, there, who};
use crate::functions::apply;
use crate::{Packages, State};

/// A transaction of the first three names, with the hash of the file noted for the second.
fn three(make: Make<'_>) -> (Case, Connection, Digest) {
    let run = Run::new(make(WIDE));
    let mine = Connection::new();
    let [first, second, third] =
        [NAMES[0], NAMES[1], NAMES[2]].map(|name| note(&run, Some(&mine), "t", name, ONE).0);
    drop((first, third));
    (run, mine, second)
}

fn commit_while(
    run: &Case,
    meanwhile: &dyn Meanwhile,
    from: &Connection,
) -> Result<Applied, Refusal> {
    run.send_while(meanwhile, &who(Some(from)), "t", "package.commit", &[])
}

pub(super) fn withdrawn_and_staged_again(make: Make<'_>, report: &mut Report) {
    let (run, mine, digest) = three(make);
    let stage = run.subject.packages().stage();
    if let Some(staged) = stage.staged(&digest) {
        staged.withdraw();
    }
    // the same bytes again: the same hash, a fresh file on the stage
    run.subject.offer(&package(NAMES[1]), ONE);
    report.check(
        stage.staged(&digest).is_some_and(|s| !s.withdrawn()),
        "the subject stages a file again",
    );
    report.check(
        commit(&run, Some(&mine), "t").is_err_and(|r| r.kind().key() == "cancelled")
            && nothing(&run),
        "a file withdrawn after its note cancels the whole commit, even staged again",
    );
}

/// Takes one package away again right after the run said it went well.
struct Loses;

impl Meanwhile for Loses {
    fn after_switch(&self, on: &dyn Packages) {
        // refused while it is not there yet
        let _ = on.remove(&package(NAMES[1]));
    }
}

pub(super) fn said_ok_but_not_there(make: Make<'_>, report: &mut Report) {
    let (run, mine, _) = three(make);
    let told = commit_while(&run, &Loses, &mine);
    report.check(
        told.is_err(),
        "a run that said ok is not believed: every package must be at its version",
    );
    report.check(
        nothing(&run) && NAMES[..3].iter().all(|n| fact(&run, n).is_none()),
        "what did arrive is put back",
    );
}

/// Someone else installs the third package after the commit looked at the system.
struct Intrudes {
    digest: Digest,
    done: AtomicBool,
}

impl Meanwhile for Intrudes {
    fn before_switch(&self, on: &dyn Packages) {
        if self.done.swap(true, Ordering::SeqCst) {
            return;
        }
        let command = command("Update", "package.update")
            .on(NAMES[2])
            .arg(ARG_VERSION, &OTHER.to_string())
            .arg(ARG_DIGEST, self.digest.as_str());
        let _ = apply(on, &who(None), &command);
        // someone else: this object knows nothing about it
        let _ = on.keep(&package(NAMES[2]), None);
    }
}

pub(super) fn not_switched_by_the_commit(make: Make<'_>, report: &mut Report) {
    let (run, mine, _) = three(make);
    let intruder = Intrudes {
        digest: run.subject.offer(&package(NAMES[2]), OTHER),
        done: AtomicBool::new(false),
    };
    // the intruder's own switch, two of the commit, and the commit's run ends before it reaches the third
    run.subject.fail_after(3);
    let told = commit_while(&run, &intruder, &mine);
    report.check(
        state(&run, NAMES[2]) == Some(there(OTHER)),
        "what the commit did not switch is never taken away",
    );
    report.check(
        told.is_err_and(|r| {
            r.kind().key() == "failed" && r.detail().contains(&format!("{}={OTHER}", NAMES[2]))
        }),
        "what stays other than before is told",
    );
    report.check(
        NAMES[..2]
            .iter()
            .all(|n| state(&run, n) == Some(State::Absent)),
        "what the commit did switch is put back",
    );
}
