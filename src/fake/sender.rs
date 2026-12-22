//! Pattern: Template Method - rules about WHO a transaction belongs to, run by [`super::transaction_conformance`]: the
//! connection of the contract (`Context::link`), person and actor of the first note.

use fs_kernel_interfaces::module::{Actor, Connection, Context};
use fs_kernel_interfaces::owner::fake::{person, sample};

use super::Report;
use super::collecting::{Case, Make, NAMES, WIDE, commit, note, note_as, nothing, state};
use super::run::{ONE, Run, caller, there, who};
use crate::State;

fn commit_as(run: &Case, who: &Context) -> Result<String, String> {
    run.send_as(who, "t", "package.commit", &[])
        .map(|a| a.text)
        .map_err(|r| r.detail().to_owned())
}

/// A sender tied to no connection gets no transaction.
pub(super) fn untied(make: Make<'_>, report: &mut Report) {
    let run = Run::new(make(WIDE));
    let refused = |detail: &str| detail == "no-connection";
    let noted = note(&run, None, "t", NAMES[0], ONE).1;
    report.check(
        noted.is_err_and(|r| refused(r.detail())),
        "a sender with the empty mark notes nothing",
    );
    let mine = Connection::new();
    report.check(
        commit(&run, Some(&mine), "t").is_err_and(|r| r.detail() == "no-transaction"),
        "the refused note opened no transaction",
    );
    let _ = note(&run, Some(&mine), "t", NAMES[0], ONE);
    report.check(
        commit_as(&run, &who(None)).is_err_and(|d| refused(&d)) && nothing(&run),
        "a sender with the empty mark commits nothing",
    );
}

/// The mark alone is not the owner: person and actor of the first note count too.
pub(super) fn same_connection_other_sender(make: Make<'_>, report: &mut Report) {
    let mine = Connection::new();
    let owner = who(Some(&mine));
    // a context is made whole: nothing turns an existing one into another sender
    let another = Context::from_connection(
        caller(),
        Actor::Person,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-000000000002"),
    )
    .over(&mine);
    let bot = Context::from_connection(caller(), Actor::Bot, sample()).over(&mine);
    for (other, rule) in [
        (
            another,
            "another person over the same connection is refused",
        ),
        (bot, "another actor over the same connection is refused"),
    ] {
        let run = Run::new(make(WIDE));
        let _ = note_as(&run, &owner, "t", NAMES[0], ONE);
        report.check(
            note_as(&run, &other, "t", NAMES[1], ONE).1.is_err()
                && commit_as(&run, &other).is_err()
                && nothing(&run),
            rule,
        );
        report.check(
            commit_as(&run, &owner).is_ok_and(|t| t == "sample=1.0.0")
                && state(&run, NAMES[1]) == Some(State::Absent),
            "what was refused is not part of the transaction",
        );
    }
}

/// A transaction ends with its connection, also for a context that is still held.
pub(super) fn dead_link(make: Make<'_>, report: &mut Report) {
    let run = Run::new(make(WIDE));
    let first = Connection::new();
    let kept = who(Some(&first));
    let _ = note_as(&run, &kept, "t", NAMES[0], ONE);
    drop(first);
    report.check(
        note_as(&run, &kept, "u", NAMES[1], ONE)
            .1
            .is_err_and(|r| r.detail() == "no-connection"),
        "a dead link notes nothing",
    );
    report.check(
        commit_as(&run, &kept).is_err() && nothing(&run),
        "a dead link commits nothing",
    );
    let next = Connection::new();
    report.check(
        commit(&run, Some(&next), "t").is_err_and(|r| r.detail() == "no-transaction"),
        "a transaction ends with its connection",
    );
    report.check(
        note(&run, Some(&next), "t", NAMES[1], ONE).1.is_ok()
            && commit(&run, Some(&next), "t").is_ok_and(|a| a.text == "sample-b=1.0.0")
            && state(&run, NAMES[0]) == Some(State::Absent)
            && state(&run, NAMES[1]) == Some(there(ONE)),
        "the name is free again and holds nothing of the dead connection",
    );
}
