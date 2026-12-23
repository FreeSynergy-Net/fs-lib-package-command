//! `package.origin`: where an installed package came from. Only what the system told is named; unreadable and silent are unknown.
//! Pattern: Adapter - the pretended system behind `OsBackend`, as a format hands its commands to the library.
mod common;

use std::sync::Arc;
use std::task::{Context as Waking, Poll, Waker};

use common::Bench;
use fs_kernel_catalogs::software::PackageName;
use fs_kernel_interfaces::module::{Actor, Applied, Caller, Context, Refusal};
use fs_kernel_interfaces::object::{Command, Host, Keyed, OsBackend, Reply, Stamped};
use fs_kernel_interfaces::owner::fake::sample;
use fs_kernel_signing::Stage;
use fs_kernel_types::Utc;
use fs_lib_package_command::fake::{OriginCase, Shelf, check_package_origin, command};
use fs_lib_package_command::{
    Fingerprint, KeyId, Native, Origin, Prepared, RepoId, SignatureClaim, State, SystemFormat,
    failed, run, serves,
};

const V4: &str = "0123456789abcdef0123456789abcdef89abcdef";
const V6: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

struct Backend(Bench);

impl Keyed for Backend {
    fn key(&self) -> &'static str {
        "pretend"
    }
}

impl OsBackend for Backend {
    fn fits(&self, _: &Host) -> bool {
        true
    }

    fn serves(&self, key: &str) -> bool {
        serves(key)
    }

    fn run<'a>(&'a self, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move { run(&self.0.object, sent) })
    }
}

fn ask(command: Command) -> Stamped {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    let who = Context::from_connection(caller, Actor::Person, sample());
    command.stamped_by_connection(who, Utc::from_millis(0))
}

fn about(name: &str) -> Command {
    command("Question", "package.origin").on(name)
}

fn now<T>(work: impl Future<Output = T>) -> T {
    let mut work = std::pin::pin!(work);
    match work.as_mut().poll(&mut Waking::from_waker(Waker::noop())) {
        Poll::Ready(done) => done,
        Poll::Pending => unreachable!("the object answers at once"),
    }
}

fn key(text: &str) -> SignatureClaim {
    SignatureClaim::KeyId(KeyId::parse(text).unwrap())
}

#[test]
fn the_rows_of_the_kit_hold() {
    let backend = Backend(Bench::new());
    backend.0.set(|w| {
        w.origins.insert(
            "keyed".into(),
            Some(Origin::Known {
                signatures: vec![key("89abcdef01234567")],
                repo: None,
            }),
        );
        w.origins.insert(
            "repoed".into(),
            Some(Origin::Known {
                signatures: vec![],
                repo: RepoId::parse("fedora"),
            }),
        );
        w.origins.insert("broken".into(), None);
    });
    let argued = ask(about("keyed").arg("version", "1.0.0"));
    let (a, b, c, d) = (
        ask(about("keyed")),
        ask(about("repoed")),
        ask(about("broken")),
        ask(about("silent")),
    );
    let case = OriginCase::new(&a, &b, &c, &d, &argued);
    assert_eq!(now(check_package_origin(&backend, case)), [] as [&str; 0]);
    let world = backend.0.system.0.lock().unwrap();
    assert_eq!((world.installs, world.removes), (0, 0));
}

#[test]
fn a_kit_row_fails_for_a_backend_that_guesses() {
    // a backend that knows nothing planted still must not be believed to have a key
    let backend = Backend(Bench::new());
    let (a, b, c, d) = (
        ask(about("keyed")),
        ask(about("repoed")),
        ask(about("broken")),
        ask(about("silent")),
    );
    let argued = ask(about("keyed").arg("version", "1.0.0"));
    let broken = now(check_package_origin(
        &backend,
        OriginCase::new(&a, &b, &c, &d, &argued),
    ));
    assert_eq!(broken.len(), 2, "{broken:?}");
}

#[test]
fn the_answer_is_read_back_exactly_and_anything_else_is_unknown() {
    let known = Origin::Known {
        signatures: vec![
            key("89abcdef01234567"),
            SignatureClaim::Fingerprint(Fingerprint::parse(V6).unwrap()),
        ],
        repo: RepoId::parse("updates-testing"),
    };
    assert_eq!(Origin::from_reply(&known.reply()), known);
    assert_eq!(Origin::Unknown.reply(), "unknown");
    for bad in [
        "",
        "unknown",
        "known key:ABCDEF0123456789",
        "known key:abc",
        "known repo:a repo:b",
        "known repo:-x",
        "known what:1",
        "knownkey:89abcdef01234567",
    ] {
        let read = Origin::from_reply(bad);
        assert!(matches!(read, Origin::Unknown), "{bad}");
    }
}

#[test]
fn newtypes_are_checked_at_the_edge() {
    assert!(KeyId::parse("89abcdef01234567").is_some());
    for bad in [
        "89ABCDEF01234567",
        "89abcdef0123456",
        "89abcdef012345678",
        "89abcdef0123456g",
        " 89abcdef0123456",
    ] {
        assert!(KeyId::parse(bad).is_none(), "{bad}");
    }
    assert!(Fingerprint::parse(V4).is_some() && Fingerprint::parse(V6).is_some());
    assert!(
        Fingerprint::parse(&V4[1..]).is_none() && Fingerprint::parse(&V4.to_uppercase()).is_none()
    );
    assert!(RepoId::parse("fedora-updates").is_some());
    for bad in ["", "-x", "a b", "a\nb", &"a".repeat(129)] {
        assert!(RepoId::parse(bad).is_none(), "{bad}");
    }
}

#[test]
fn a_key_id_names_the_signer_only_by_the_last_16_digits_and_a_fingerprint_only_in_full() {
    let signer = Fingerprint::parse(V4).unwrap();
    assert_eq!(signer.key_id().unwrap().as_str(), &V4[24..]);
    let by_id = Origin::Known {
        signatures: vec![key("0123456789abcdef"), key("0123456789abcdef")],
        repo: None,
    };
    // the FIRST 16 digits are not the key id of a version 4 key
    assert!(!by_id.signed_by(&signer));
    let last = Origin::Known {
        signatures: vec![SignatureClaim::KeyId(signer.key_id().unwrap())],
        repo: None,
    };
    assert!(last.signed_by(&signer));
    let other = Fingerprint::parse(&format!("{}{}", &V4[..24], "ffffffffffffffff")).unwrap();
    assert!(!last.signed_by(&other));
    let full = Origin::Known {
        signatures: vec![SignatureClaim::Fingerprint(signer.clone())],
        repo: None,
    };
    assert!(full.signed_by(&signer) && !full.signed_by(&other));
    // any of several signatures may name the signer
    let several = Origin::Known {
        signatures: vec![
            key("ffffffffffffffff"),
            SignatureClaim::KeyId(signer.key_id().unwrap()),
        ],
        repo: None,
    };
    assert!(several.signed_by(&signer));
    // a repository alone and unknown never match
    let repo = Origin::Known {
        signatures: vec![],
        repo: RepoId::parse("freesynergy"),
    };
    assert!(!repo.signed_by(&signer) && !Origin::Unknown.signed_by(&signer));
}

/// A format that does not override `origin`: the default of the library.
struct Quiet;

impl SystemFormat for Quiet {
    fn state(&self, _: &PackageName) -> Result<State, Refusal> {
        Ok(State::Absent)
    }

    fn prepare<'a>(&'a self, _: &PackageName, _: &[u8]) -> Result<Box<dyn Prepared + 'a>, Refusal> {
        Err(failed("not here"))
    }

    fn remove(&self, _: &PackageName) -> Result<(), Refusal> {
        Err(failed("not here"))
    }
}

#[test]
fn a_format_that_says_nothing_is_unknown() {
    let shelf = Arc::new(Shelf::default());
    let object = Native::new(Quiet, shelf as Arc<dyn Stage>);
    let text = run(&object, &ask(about("tasks"))).expect("answered").text;
    assert_eq!(text, "unknown");
}

#[test]
fn a_version_6_fingerprint_has_no_key_id_and_matches_only_in_full() {
    let signer = Fingerprint::parse(V6).unwrap();
    assert!(signer.key_id().is_none());
    // neither the last nor the first 16 digits name a version 6 signer
    for id in [&V6[48..], &V6[..16]] {
        let claim = Origin::Known {
            signatures: vec![key(id)],
            repo: None,
        };
        assert!(!claim.signed_by(&signer), "{id}");
    }
    let full = Origin::Known {
        signatures: vec![SignatureClaim::Fingerprint(signer.clone())],
        repo: None,
    };
    assert!(full.signed_by(&signer));
    // a version 4 fingerprint gives the last 16
    assert_eq!(
        Fingerprint::parse(V4).unwrap().key_id().unwrap().as_str(),
        &V4[24..]
    );
}
