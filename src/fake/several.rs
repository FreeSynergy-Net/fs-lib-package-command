//! Pattern: Template Method - the rules of a transaction, run against every [`Collecting`] object
//! ([`transaction_conformance`]).

use fs_interfaces::module::{Applied, Refusal};

use super::Report;
use super::collecting::{Case, Make, NAMES, WIDE, commit, fact, note, nothing, state};
use super::meanwhile;
use super::run::{ONE, Run, TWO, there};
use crate::{Bounds, Connection, State};

fn owner(make: Make<'_>, report: &mut Report) {
    let run = Run::new(make(WIDE));
    let (mine, other) = (Connection::new(), Connection::new());
    let noted = note(&run, Some(&mine), "t", NAMES[0], ONE).1;
    report.check(
        noted.is_ok_and(|a| a.text == "noted") && nothing(&run),
        "a note changes nothing and is not called installed",
    );
    report.check(
        note(&run, Some(&other), "t", NAMES[1], ONE).1.is_err(),
        "another connection cannot note under the name",
    );
    report.check(
        commit(&run, Some(&other), "t").is_err() && nothing(&run),
        "another connection cannot commit",
    );
    report.check(
        note(&run, None, "t", NAMES[1], ONE).1.is_err() && commit(&run, None, "t").is_err(),
        "without a connection there is no transaction",
    );
    report.check(
        note(&run, Some(&mine), "t", NAMES[1], TWO).1.is_ok(),
        "the owner notes more",
    );
    let done = commit(&run, Some(&mine), "t");
    report.check(
        done.is_ok_and(|a| a.text == "sample=1.0.0 sample-b=2.0.0"),
        "the commit answers what was applied and nothing of the others",
    );
    report.check(
        state(&run, NAMES[0]) == Some(there(ONE)) && state(&run, NAMES[1]) == Some(there(TWO)),
        "after the commit every package is at its version",
    );
    report.check(
        NAMES[..2]
            .iter()
            .all(|n| fact(&run, n) == Some(State::Absent)),
        "after the commit every package has its own fact",
    );
    report.check(
        run.restore(None)
            && state(&run, NAMES[0]) == Some(State::Absent)
            && state(&run, NAMES[1]) == Some(there(TWO)),
        "every package has its own way back",
    );
    report.check(
        commit(&run, Some(&mine), "t").is_err(),
        "a commit uses the transaction up",
    );
}

fn gone_connection(make: Make<'_>, report: &mut Report) {
    let run = Run::new(make(WIDE));
    let first = Connection::new();
    let _ = note(&run, Some(&first), "t", NAMES[0], ONE);
    drop(first);
    report.check(
        commit(&run, Some(&Connection::new()), "t").is_err() && nothing(&run),
        "a transaction ends with its connection",
    );
}

fn once(make: Make<'_>, report: &mut Report) {
    let run = Run::new(make(WIDE));
    let mine = Connection::new();
    let _ = note(&run, Some(&mine), "t", NAMES[0], ONE);
    report.check(
        note(&run, Some(&mine), "t", NAMES[0], TWO).1.is_err(),
        "a package is noted only once",
    );
    report.check(
        commit(&run, Some(&mine), "t").is_ok() && state(&run, NAMES[0]) == Some(there(ONE)),
        "the refused second note changed nothing in the transaction",
    );
}

fn checked_again(make: Make<'_>, report: &mut Report) {
    for withdraw in [true, false] {
        let run = Run::new(make(WIDE));
        let mine = Connection::new();
        let _ = note(&run, Some(&mine), "t", NAMES[0], ONE);
        let (digest, _) = note(&run, Some(&mine), "t", NAMES[1], ONE);
        if withdraw {
            if let Some(staged) = run.subject.packages().stage().staged(&digest) {
                staged.withdraw();
            }
        } else {
            run.subject.unstage(&digest);
        }
        let told = commit(&run, Some(&mine), "t");
        report.check(
            told.is_err_and(|r| !withdraw || r.kind == "cancelled") && nothing(&run),
            "a file withdrawn or gone after its note stops the whole commit",
        );
        report.check(
            NAMES[..2].iter().all(|n| fact(&run, n).is_none()),
            "a stopped commit leaves no fact",
        );
        report.check(
            commit(&run, Some(&mine), "t").is_err(),
            "a refused commit uses the transaction up too",
        );
    }
}

/// A failed commit: every package is as before with the fact from before, or the answer is `failed`, names it where it
/// stands, and its fact says what was replaced. Never `installed`.
fn honest(
    run: &Case,
    told: &Result<Applied, Refusal>,
    before: &State,
    earlier: Option<&State>,
) -> bool {
    let Err(refused) = told else {
        return false;
    };
    NAMES[..3].iter().all(|name| {
        let Some(now) = state(run, name) else {
            return false;
        };
        if &now == before {
            return fact(run, name).as_ref() == earlier;
        }
        let at = match &now {
            State::Absent => "absent".to_owned(),
            State::Present(Some(v)) => v.to_string(),
            State::Present(None) => "unknown".to_owned(),
        };
        refused.kind == "failed"
            && refused.detail.contains(&format!("{name}={at}"))
            && fact(run, name).as_ref() == Some(before)
    })
}

fn failing_install(make: Make<'_>, report: &mut Report) {
    for k in 0..3 {
        let run = Run::new(make(WIDE));
        let mine = Connection::new();
        for name in &NAMES[..3] {
            let _ = note(&run, Some(&mine), "t", name, ONE);
        }
        run.subject.fail_after(k);
        let told = commit(&run, Some(&mine), "t");
        report.check(
            honest(&run, &told, &State::Absent, None),
            "a failed first install of several is honest",
        );
        report.check(nothing(&run), "new packages are taken away again");
    }
}

fn failing_update(make: Make<'_>, report: &mut Report) {
    for k in 0..3 {
        let run = Run::new(make(WIDE));
        let mine = Connection::new();
        for under in [ONE, TWO] {
            for name in &NAMES[..3] {
                let _ = note(&run, Some(&mine), "t", name, under);
            }
            if under == TWO {
                run.subject.fail_after(k);
            }
            let told = commit(&run, Some(&mine), "t");
            if under == TWO {
                report.check(
                    honest(&run, &told, &there(ONE), Some(&State::Absent)),
                    "a failed update of several is honest",
                );
            }
        }
    }
}

fn cannot_put_back(make: Make<'_>, report: &mut Report) {
    let run = Run::new(make(WIDE));
    let mine = Connection::new();
    for name in &NAMES[..3] {
        let _ = note(&run, Some(&mine), "t", name, ONE);
    }
    if !run.subject.ignore_removals() {
        report
            .skipped
            .push("a way back that does nothing is told for several".into());
        return;
    }
    run.subject.fail_after(2);
    let told = commit(&run, Some(&mine), "t");
    report.check(
        told.as_ref().is_err_and(|r| r.kind == "failed")
            && honest(&run, &told, &State::Absent, None),
        "what cannot be put back is told per package",
    );
}

fn bounded(make: Make<'_>, report: &mut Report) {
    let run = Run::new(make(WIDE));
    let mine = Connection::new();
    for name in &NAMES[..3] {
        let _ = note(&run, Some(&mine), "t", name, ONE);
    }
    report.check(
        note(&run, Some(&mine), "t", NAMES[3], ONE).1.is_err(),
        "more packages than the bound are refused",
    );
    let second = note(&run, Some(&mine), "u", NAMES[3], ONE).1;
    report.check(
        second.is_ok() && note(&run, Some(&mine), "v", NAMES[3], ONE).1.is_err(),
        "more open transactions than the bound are refused",
    );
    let long = "x".repeat(65);
    for name in ["", "A", "a/b", "a b", long.as_str()] {
        report.check(
            note(&run, Some(&mine), name, NAMES[0], ONE).1.is_err(),
            "a name that is not a transaction name is refused",
        );
    }
    let short = Run::new(make(Bounds { seconds: 0, ..WIDE }));
    let _ = note(&short, Some(&mine), "t", NAMES[0], ONE);
    report.check(
        note(&short, Some(&mine), "t", NAMES[1], ONE).1.is_err(),
        "nothing is noted into a transaction whose time is over",
    );
    report.check(
        commit(&short, Some(&mine), "t").is_err() && nothing(&short),
        "a transaction whose time is over is not applied",
    );
}

const RULES: &[fn(Make<'_>, &mut Report)] = &[
    owner,
    gone_connection,
    once,
    checked_again,
    failing_install,
    failing_update,
    cannot_put_back,
    bounded,
    meanwhile::withdrawn_and_staged_again,
    meanwhile::said_ok_but_not_there,
    meanwhile::not_switched_by_the_commit,
];

/// Runs every rule of a transaction; `make` gives a fresh subject whose object takes transactions within the bounds.
#[must_use]
pub fn transaction_conformance(make: Make<'_>) -> Report {
    let mut report = Report::default();
    for rule in RULES {
        rule(make, &mut report);
    }
    report
}
