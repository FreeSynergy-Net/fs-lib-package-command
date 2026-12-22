//! The rules every format runs hold for [`Native`], and an object that keeps no fact does not pass them.

mod common;

use common::Bench;
use fs_kernel_catalogs::software::{PackageName, Version};
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_signing::{Digest, Stage};
use fs_lib_package_command::fake::{Subject, conformance, transaction_conformance};
use fs_lib_package_command::{Order, Packages, State};

#[test]
fn a_system_format_conforms() {
    let report = conformance(&|| Box::new(Bench::new()));
    assert_eq!(report.failures, Vec::<String>::new());
    assert!(report.checked > 20);
    assert_eq!(report.skipped.len(), 2);
}

#[test]
fn a_system_format_keeps_the_rules_of_a_transaction_one_by_one_and_in_one_run() {
    for at_once in [false, true] {
        let report = transaction_conformance(&|bounds| {
            let bench = Bench::bounded(bounds);
            bench.set(|w| w.at_once = at_once);
            Box::new(bench)
        });
        assert_eq!(report.failures, Vec::<String>::new(), "at once: {at_once}");
        assert!(report.checked > 35);
        assert_eq!(report.skipped, Vec::<String>::new());
    }
}

/// Switches without keeping what it replaced, and claims a fact that allows everything.
struct Careless(Bench);

#[allow(clippy::result_large_err)]
impl Packages for Careless {
    fn stage(&self) -> &dyn Stage {
        self.0.object.stage()
    }
    fn state(&self, name: &PackageName) -> Result<State, Refusal> {
        self.0.object.state(name)
    }
    fn place(&self, order: &Order<'_>) -> Result<(), Refusal> {
        let done = self.0.object.place(order);
        self.0.object.keep(order.name(), None)?;
        done
    }
    fn go_back(&self, name: &PackageName, to: &State) -> Result<(), Refusal> {
        self.0.object.go_back(name, to)
    }
    fn remove(&self, name: &PackageName) -> Result<(), Refusal> {
        self.0.object.remove(name)
    }
    fn replaced(&self, _: &PackageName) -> Option<State> {
        Some(State::Absent)
    }
    fn keep(&self, _: &PackageName, _: Option<State>) -> Result<(), Refusal> {
        Ok(())
    }
}

impl Subject for Careless {
    fn packages(&self) -> &dyn Packages {
        self
    }
    fn offer(&self, name: &PackageName, version: Version) -> Digest {
        self.0.offer(name, version)
    }
    fn fail_next_switch(&self) {
        self.0.fail_next_switch();
    }
    fn jam_keeping(&self) -> bool {
        true
    }
    fn ignore_removals(&self) -> bool {
        self.0.ignore_removals()
    }
}

#[test]
fn an_object_that_keeps_no_fact_does_not_pass() {
    let report = conformance(&|| Box::new(Careless(Bench::new())));
    for rule in [
        "after an update the fact is what was there before",
        "keeping none drops the fact",
        "a fact that cannot be kept stops an update before the switch",
    ] {
        assert!(report.failures.iter().any(|f| f == rule), "{rule}");
    }
}
