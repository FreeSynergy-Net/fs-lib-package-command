//! `package.running`: whether a program of the package runs now. Only the system's clear answers are yes and no; what cannot be
//! asked, and a format that says nothing, is unknown.
//! Pattern: Adapter - the pretended system behind the command of the library.
mod common;

use common::Bench;
use fs_kernel_interfaces::module::{Actor, Caller, Context};
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_interfaces::owner::fake::sample;
use fs_kernel_types::Utc;
use fs_lib_package_command::fake::command;
use fs_lib_package_command::{Running, run, serves};

fn ask(name: &str) -> Stamped {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    let who = Context::from_connection(caller, Actor::Person, sample());
    command("Question", "package.running")
        .on(name)
        .stamped_by_connection(who, Utc::from_millis(0))
}

fn answer(bench: &Bench, running: Option<Running>) -> String {
    bench.system.0.lock().unwrap().running = running;
    run(&bench.object, &ask("tasks"))
        .expect("a question is answered")
        .text
}

#[test]
fn the_command_is_served_and_says_yes_no_or_unknown() {
    assert!(serves("package.running"));
    let bench = Bench::new();
    assert_eq!(answer(&bench, Some(Running::Yes)), "yes");
    assert_eq!(answer(&bench, Some(Running::No)), "no");
    assert_eq!(answer(&bench, Some(Running::Unknown)), "unknown");
}

#[test]
fn a_format_that_says_nothing_and_a_system_that_cannot_be_asked_are_unknown_never_no() {
    let bench = Bench::new();
    assert_eq!(answer(&bench, None), "unknown");
    bench.system.0.lock().unwrap().mute = true;
    assert_eq!(answer(&bench, Some(Running::No)), "unknown");
}

#[test]
fn the_question_changes_nothing_and_takes_no_argument() {
    let bench = Bench::new();
    answer(&bench, Some(Running::No));
    let world = bench.system.0.lock().unwrap();
    assert_eq!((world.installs, world.removes), (0, 0));
    drop(world);
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    let who = Context::from_connection(caller, Actor::Person, sample());
    let with = command("Question", "package.running")
        .on("tasks")
        .arg("version", "1.0.0")
        .stamped_by_connection(who, Utc::from_millis(0));
    assert!(run(&bench.object, &with).is_err());
}
