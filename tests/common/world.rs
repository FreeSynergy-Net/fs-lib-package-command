//! Pattern: Test Double - how the pretended system changes.

use fs_interfaces::module::Refusal;
use fs_kernel_catalogs::software::Version;
use fs_lib_package_command::{State, refusal};

use super::World;

impl World {
    fn main(name: &str) -> bool {
        name == "tasks" || name == "sample"
    }

    pub(super) fn get(&self, name: &str) -> Option<Version> {
        if Self::main(name) {
            self.installed
        } else {
            self.others.get(name).copied()
        }
    }

    pub(super) fn put(&mut self, name: &str, version: Option<Version>) {
        if Self::main(name) {
            self.installed = version;
        } else if let Some(version) = version {
            self.others.insert(name.to_owned(), version);
        } else {
            self.others.remove(name);
        }
    }

    /// One package of a run is installed.
    pub(super) fn switch(&mut self, name: &str, version: Option<Version>) -> Result<(), Refusal> {
        if let Some(left) = self.fail_after {
            self.fail_after = left.checked_sub(1);
            if left == 0 {
                return Err(refusal("failed", 500, "boom"));
            }
        }
        if std::mem::take(&mut self.fail) {
            if let Some(half) = self.half {
                self.put(name, Some(half));
            }
            return Err(refusal("failed", 500, "boom"));
        }
        let lands = match &self.lands {
            Some(State::Absent) => None,
            Some(State::Present(v)) => *v,
            None => version,
        };
        self.put(name, lands);
        Ok(())
    }
}
