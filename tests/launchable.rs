//! `package.launchable`: the program of an installed package a person may start. Only what the system found is named; nothing a caller
//! says is part of it.
//! Pattern: Adapter - the pretended system behind the command of the library.
mod common;

use std::path::Path;

use common::Bench;
use fs_kernel_interfaces::module::{Actor, Caller, Context};
use fs_kernel_interfaces::object::{Command, Stamped};
use fs_kernel_interfaces::owner::fake::sample;
use fs_kernel_types::Utc;
use fs_lib_package_command::fake::command;
use fs_lib_package_command::{Launch, run, serves};

fn stamp(command: Command) -> Stamped {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    let who = Context::from_connection(caller, Actor::Person, sample());
    command.stamped_by_connection(who, Utc::from_millis(0))
}

fn answer(bench: &Bench) -> String {
    let ask = command("Question", "package.launchable").on("tasks");
    run(&bench.object, &stamp(ask))
        .expect("a question is answered")
        .text
}

/// An absolute path of the platform the test runs on (a `/usr/...` path is not absolute on Windows).
const ABS: &str = if cfg!(windows) {
    r"C:\usr\bin\fs-tasks"
} else {
    "/usr/bin/fs-tasks"
};

#[test]
fn an_absolute_clean_path_makes_a_launch_nothing_else_does() {
    assert!(Launch::of(Path::new(ABS)).is_some());
    for bad in [
        "fs-tasks",
        "bin/fs-tasks",
        "/usr/../bin/fs-tasks",
        r"C:\usr\..\bin\fs-tasks",
        r"C:\usr\.. \bin\fs-tasks",
        r"C:\usr\...\bin\fs-tasks",
        r"C:\usr\a:s\fs-tasks",
        r"C:\usr\NUL\fs-tasks",
        "/usr/./bin/x",
        "/usr/bin/a\nb",
        "",
    ] {
        assert!(Launch::of(Path::new(bad)).is_none(), "{bad:?}");
    }
}

#[test]
fn the_command_names_what_the_system_found_or_none() {
    assert!(serves("package.launchable"));
    let bench = Bench::new();
    assert_eq!(answer(&bench), "none");
    bench.system.0.lock().unwrap().launch = Launch::of(Path::new(ABS));
    assert_eq!(answer(&bench), format!("launch {ABS}"));
}

#[test]
fn a_system_that_cannot_be_asked_answers_none_never_a_guess_and_the_question_takes_no_argument() {
    let bench = Bench::new();
    bench.system.0.lock().unwrap().launch = Launch::of(Path::new(ABS));
    bench.system.0.lock().unwrap().mute = true;
    assert_eq!(answer(&bench), "none");
    let with = command("Question", "package.launchable")
        .on("tasks")
        .arg("path", "/bin/sh");
    assert!(run(&bench.object, &stamp(with)).is_err());
}
