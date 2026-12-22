//! What the conformance run cannot see from outside: the one run of the system, a cancel between the steps, a file that
//! is not what was named, and an object without transactions.

#![allow(clippy::result_large_err)] // the refusal of the contract, returned as it is

mod common;

use common::{Bench, stamped_over};
use fs_kernel_interfaces::module::{Applied, Connection, Refusal};
use fs_kernel_interfaces::object::Keyed;
use fs_kernel_signing::Stage;
use fs_lib_package_command::fake::{Shelf, command};
use fs_lib_package_command::{Native, run, serves};
use std::sync::Arc;

fn send(
    bench: &Bench,
    from: &Connection,
    key: &str,
    record: &str,
    args: &[(&str, &str)],
) -> Result<Applied, Refusal> {
    let mut command = command("Update", key).on(record);
    for (path, text) in args {
        command = command.arg(path, text);
    }
    run(&bench.object, &stamped_over(command, from))
}

fn note(bench: &Bench, from: &Connection, name: &str, file: &str) -> Result<String, String> {
    let digest = bench.shelf.put(file.as_bytes()).verified().digest().clone();
    let args = [
        ("version", "1.0.0"),
        ("digest", digest.as_str()),
        ("transaction", "t"),
    ];
    send(bench, from, "package.install", name, &args)
        .map(|a| a.text)
        .map_err(|r| r.detail().to_owned())
}

#[test]
fn the_files_of_a_transaction_reach_the_system_in_one_run() {
    let bench = Bench::new();
    bench.set(|w| w.at_once = true);
    let me = Connection::new();
    note(&bench, &me, "tasks", "tasks|1.0.0").unwrap();
    note(&bench, &me, "other", "other|1.0.0").unwrap();
    assert!(serves("package.commit"));
    send(&bench, &me, "package.commit", "t", &[]).unwrap();
    assert_eq!(
        bench.world(|w| (w.together_runs, w.installs, w.waiting)),
        (1, 0, 0)
    );
}

#[test]
fn a_file_that_is_not_what_was_named_is_never_noted() {
    let bench = Bench::new();
    let me = Connection::new();
    assert_eq!(
        note(&bench, &me, "tasks", "other|1.0.0"),
        Err("not-the-named-package".into())
    );
    let told = send(&bench, &me, "package.commit", "t", &[]).unwrap_err();
    assert_eq!(told.detail(), "no-transaction");
    assert_eq!(bench.world(|w| (w.installs, w.waiting)), (0, 0));
}

#[test]
fn a_commit_with_an_argument_is_refused_and_leaves_the_transaction() {
    let bench = Bench::new();
    let me = Connection::new();
    note(&bench, &me, "tasks", "tasks|1.0.0").unwrap();
    let args = [("version", "1.0.0")];
    let told = send(&bench, &me, "package.commit", "t", &args).unwrap_err();
    assert_eq!(told.detail(), "unknown-argument");
    assert_eq!(bench.world(|w| w.installs), 0);
    send(&bench, &me, "package.commit", "t", &[]).unwrap();
    assert_eq!(bench.world(|w| w.installs), 1);
}

#[test]
fn a_withdrawal_while_the_commit_runs_switches_nothing_more() {
    let bench = Bench::new();
    let me = Connection::new();
    note(&bench, &me, "tasks", "tasks|1.0.0").unwrap();
    note(&bench, &me, "other", "other|1.0.0").unwrap();
    // withdrawn while a file is read, so after the first look of the commit
    let staged = bench.shelf.staged(&Shelf::digest(b"other|1.0.0")).unwrap();
    bench.set(|w| w.cancel = Some(staged));
    let told = send(&bench, &me, "package.commit", "t", &[]).unwrap_err();
    assert_eq!(told.kind().key(), "cancelled");
    assert_eq!(bench.world(|w| w.installs), 0);
}

#[test]
fn an_object_without_bounds_takes_no_transaction() {
    let bench = Bench::new();
    let stage = Arc::clone(&bench.shelf) as Arc<dyn Stage>;
    let plain = Native::new(bench.system.clone(), stage);
    let me = Connection::new();
    let command = command("Update", "package.commit").on("t");
    let told = run(&plain, &stamped_over(command, &me)).unwrap_err();
    assert_eq!(told.kind().key(), "unsupported");
}
