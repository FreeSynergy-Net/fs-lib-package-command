//! The door: what is refused before a format is asked for anything.

mod common;

use common::{Bench, stamped};
use fs_kernel_interfaces::object::Keyed;
use fs_kernel_signing::Staged;
use fs_lib_package_command::fake::{Shelf, command};
use fs_lib_package_command::{run, serves};

const FILE: &[u8] = b"tasks|1.0.0";

fn detail(bench: &Bench, key: &str, record: &str, args: &[(&str, &str)]) -> String {
    bench
        .send(key, record, args)
        .unwrap_err()
        .detail()
        .to_owned()
}

#[test]
fn only_a_plain_name_known_arguments_and_each_once() {
    let bench = Bench::new();
    bench.shelf.put(FILE);
    let digest = Shelf::digest(FILE);
    let good = [("version", "1.0.0"), ("digest", digest.as_str())];
    for key in [
        "package.install",
        "package.update",
        "package.restore",
        "package.uninstall",
    ] {
        assert!(serves(key));
        for name in ["-y", "../x", "a b", " tasks", ".x", ""] {
            assert_eq!(detail(&bench, key, name, &[]), "bad-name", "{key} {name:?}");
        }
        assert_eq!(
            detail(&bench, key, "tasks", &[("versoin", "1.0.0")]),
            "unknown-argument"
        );
        let no_record = stamped(command("Update", key));
        assert_eq!(
            run(&bench.object, &no_record)
                .unwrap_err()
                .detail()
                .to_owned(),
            "no-record"
        );
    }
    for key in ["package.install", "package.update", "package.restore"] {
        let twice = [("version", "1.0.0"), ("version", "2.0.0")];
        assert_eq!(detail(&bench, key, "tasks", &twice), "argument-twice");
    }
    assert_eq!(
        detail(&bench, "package.uninstall", "tasks", &good),
        "unknown-argument"
    );
    assert_eq!(
        detail(&bench, "package.restore", "tasks", &good),
        "unknown-argument"
    );
    assert_eq!(
        detail(&bench, "package.install", "tasks", &good[1..]),
        "no-version"
    );
    assert_eq!(
        detail(&bench, "package.install", "tasks", &good[..1]),
        "no-digest"
    );
    let bad = [("version", "one"), good[1]];
    assert_eq!(
        detail(&bench, "package.install", "tasks", &bad),
        "bad-version"
    );
    let bad = [good[0], ("digest", "abc")];
    assert_eq!(
        detail(&bench, "package.install", "tasks", &bad),
        "bad-digest"
    );
    for source in ["a\nb", &"x".repeat(2049)] {
        let args = [good[0], good[1], ("source", source)];
        assert_eq!(
            detail(&bench, "package.install", "tasks", &args),
            "bad-source"
        );
    }
    assert!(!serves("files.list"));
    assert_eq!(
        bench
            .send("files.list", "tasks", &[])
            .unwrap_err()
            .kind()
            .key(),
        "unsupported"
    );
    assert_eq!(bench.world(|w| (w.installs, w.removes)), (0, 0));
    let args = [good[0], good[1], ("source", &"x".repeat(2048))];
    assert_eq!(
        bench.send("package.install", "tasks", &args).unwrap().text,
        "installed"
    );
}

#[test]
fn the_stage_is_not_believed_and_the_bytes_are_measured() {
    let bench = Bench::new();
    let digest = Shelf::digest(FILE);
    let args = [("version", "1.0.0"), ("digest", digest.as_str())];
    let send = || detail(&bench, "package.install", "tasks", &args);
    assert_eq!(send(), "not-staged");
    let other = bench.shelf.put(b"tasks|9.9.9").verified().clone();
    bench.shelf.put_as(
        digest.clone(),
        Staged::new(other, b"tasks|9.9.9".to_vec()).unwrap(),
    );
    assert_eq!(send(), "wrong-proof");
    // A stage that holds other bytes than the ones proved cannot be made any more (`Staged::new` refuses it).
    bench.shelf.put(FILE).withdraw();
    assert_eq!(send(), "cancelled");
    assert_eq!(bench.world(|w| (w.installs, w.waiting)), (0, 0));
}
