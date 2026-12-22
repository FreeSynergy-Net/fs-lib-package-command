//! The rules of a system package: the file is what was asked, the way back, what a failed run leaves.

mod common;

use common::Bench;
use fs_kernel_catalogs::software::Version;
use fs_kernel_interfaces::object::Keyed;
use fs_lib_package_command::State;
use fs_lib_package_command::fake::Shelf;

const ONE: Version = Version::new(1, 0, 0);
const TWO: Version = Version::new(2, 0, 0);

fn at(version: Version) -> State {
    State::Present(Some(version))
}

#[test]
fn a_file_that_is_not_what_was_asked_never_reaches_the_package_manager() {
    let bench = Bench::new();
    for file in ["other|2.0.0", "tasks|1.0.0", "tasks|new", "tasks"] {
        let told = bench.place("2.0.0", file).unwrap_err();
        let why = if file.contains('|') {
            "not-the-named-package"
        } else {
            "unreadable"
        };
        assert_eq!(told, why, "{file}");
    }
    assert_eq!(bench.world(|w| (w.installs, w.waiting)), (0, 0));
    assert_eq!(bench.fact(), None);
}

#[test]
fn a_run_that_says_ok_must_have_arrived_and_the_fact_stays() {
    for (lands, mute_after) in [
        (Some(at(ONE)), false),
        (Some(State::Absent), false),
        (None, true),
    ] {
        let bench = Bench::new();
        bench.set(|w| w.installed = Some(ONE));
        bench.set(|w| {
            w.lands = lands;
            w.mute_after = mute_after;
        });
        assert_eq!(bench.update("2.0.0"), Err("not-as-asked".into()));
        assert_eq!(bench.fact(), Some(at(ONE)));
        assert_eq!(bench.world(|w| w.waiting), 0);
    }
}

#[test]
fn a_system_that_cannot_be_asked_or_a_cancel_starts_nothing() {
    let bench = Bench::new();
    bench.set(|w| w.mute = true);
    assert_eq!(bench.update("1.0.0"), Err("mute".into()));
    assert_eq!(bench.restore(None), Err("mute".into()));
    bench.set(|w| w.mute = false);
    let staged = bench.shelf.put(b"tasks|1.0.0");
    bench.set(|w| w.cancel = Some(staged));
    let digest = Shelf::digest(b"tasks|1.0.0");
    let args = [("version", "1.0.0"), ("digest", digest.as_str())];
    let told = bench.send("package.update", "tasks", &args).unwrap_err();
    assert_eq!(told.kind().key(), "cancelled");
    assert_eq!(bench.world(|w| (w.installs, w.waiting)), (0, 0));
    assert_eq!(bench.fact(), None);
}

#[test]
fn the_way_back_never_downgrades_and_a_half_run_may_be_taken_away() {
    let bench = Bench::new();
    bench.update("1.0.0").unwrap();
    bench.update("2.0.0").unwrap();
    assert_eq!(bench.restore(Some("1.0.0")), Err("not-restored".into()));
    assert_eq!(bench.fact(), Some(at(ONE)));
    // a failed run that changed nothing keeps the earlier fact
    bench.set(|w| w.fail = true);
    assert_eq!(bench.update("3.0.0"), Err("boom".into()));
    assert_eq!(bench.fact(), Some(at(ONE)));
    assert_eq!(bench.restore(Some("2.0.0")), Ok(()));
    assert_eq!(bench.fact(), None);
    // a failed run that left something behind keeps what was there before it: nothing
    bench.set(|w| w.installed = None);
    bench.set(|w| {
        w.fail = true;
        w.half = Some(TWO);
    });
    assert_eq!(bench.update("2.0.0"), Err("boom".into()));
    assert_eq!(bench.fact(), Some(State::Absent));
    // the person does not confirm the removal: the fact stays
    bench.set(|w| w.fail = true);
    assert_eq!(bench.restore(None), Err("boom".into()));
    assert_eq!(bench.restore(None), Ok(()));
    assert_eq!(bench.world(|w| (w.installed, w.removes)), (None, 2));
}
