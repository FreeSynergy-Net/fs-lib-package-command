//! The rows of `package.state` of the contract against a system format, and what each state answers.
//! Pattern: Adapter - the pretended system behind `OsBackend`, as a format hands its commands to the library.
mod common;

use std::task::{Context as Waking, Poll, Waker};

use common::Bench;
use fs_kernel_catalogs::software::Version;
use fs_kernel_interfaces::module::{Actor, Applied, Caller, Context};
use fs_kernel_interfaces::object::{
    Command, Host, Keyed, OsBackend, PACKAGE_STATE, Presence, Reply, Stamped, StateCase,
    check_package_state, check_state_unaskable,
};
use fs_kernel_interfaces::owner::fake::sample;
use fs_kernel_types::Utc;
use fs_lib_package_command::fake::command;
use fs_lib_package_command::{State, run, serves};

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

fn now<T>(work: impl Future<Output = T>) -> T {
    let mut work = std::pin::pin!(work);
    match work.as_mut().poll(&mut Waking::from_waker(Waker::noop())) {
        Poll::Ready(done) => done,
        Poll::Pending => unreachable!("the object answers at once"),
    }
}

#[test]
fn the_rows_of_the_contract_hold() {
    let backend = Backend(Bench::new());
    backend.0.system.0.lock().unwrap().installed = Some(Version::new(1, 0, 0));
    let on = |name: &str| command("Question", PACKAGE_STATE).on(name);
    let (absent, there) = (ask(on("nothing")), ask(on("tasks")));
    let argued = ask(on("tasks").arg("version", "1.0.0"));
    let case = StateCase::new(&absent, &there, "1.0.0", &argued);
    assert_eq!(now(check_package_state(&backend, case)), [] as [&str; 0]);

    backend.0.system.0.lock().unwrap().mute = true;
    assert_eq!(
        now(check_state_unaskable(&backend, &there)),
        [] as [&str; 0]
    );
    let reply = now(backend.run(&there)).expect("a question that fails is answered");
    assert_eq!(Presence::answered(&reply), Presence::Unknown);
    let world = backend.0.system.0.lock().unwrap();
    assert_eq!((world.installs, world.removes), (0, 0));
}

#[test]
fn only_a_state_that_says_nothing_is_there_is_absent() {
    assert_eq!(State::Absent.presence(), Presence::Absent);
    assert_eq!(State::Present(None).presence(), Presence::Unknown);
    let version = Version::parse("0.1.0~rc.6");
    assert_eq!(
        State::Present(version).presence(),
        Presence::present("0.1.0-rc.6")
    );
}
