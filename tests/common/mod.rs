//! Pattern: Test Double - a system format that starts nothing and touches nothing, and the way to send a command.
#![allow(dead_code, clippy::result_large_err)] // each test file uses its part

use std::sync::{Arc, Mutex};

use fs_interfaces::module::{Actor, Applied, Caller, Context as Who, Refusal};
use fs_interfaces::object::{Command, Stamped};
use fs_interfaces::owner::fake::sample;
use fs_kernel_catalogs::software::{PackageName, Version};
use fs_kernel_signing::{Digest, Stage, Staged};
use fs_lib_package_command::fake::{Shelf, Subject};
use fs_lib_package_command::{Native, Packages, Prepared, State, SystemFormat, refusal, run};
use fs_types::Utc;

/// What the pretended system has and does. The bytes of a pretended package are `name|version`.
#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // switches of a test double, independent of each other
pub struct World {
    pub installed: Option<Version>,
    /// The next install or removal fails and changes nothing.
    pub fail: bool,
    /// A removal says it went well and does nothing.
    pub deaf: bool,
    /// What the system is at after an install that says it went well; `None`: at what the file holds.
    pub lands: Option<State>,
    /// A failing install leaves this behind.
    pub half: Option<Version>,
    /// The system cannot be asked.
    pub mute: bool,
    /// The system cannot be asked any more after the next install.
    pub mute_after: bool,
    /// Withdrawn while the file is read.
    pub cancel: Option<Arc<Staged>>,
    pub installs: usize,
    pub removes: usize,
    /// Files that are prepared and not yet dropped.
    pub waiting: usize,
}

#[derive(Clone, Default)]
pub struct Pretend(pub Arc<Mutex<World>>);

struct File<'a> {
    of: &'a Pretend,
    text: String,
}

impl Drop for File<'_> {
    fn drop(&mut self) {
        self.of.0.lock().unwrap().waiting -= 1;
    }
}

impl Prepared for File<'_> {
    fn holds(&self) -> Result<(String, Option<Version>), Refusal> {
        if let Some(staged) = &self.of.0.lock().unwrap().cancel {
            staged.withdraw();
        }
        let (name, version) = self
            .text
            .split_once('|')
            .ok_or_else(|| refusal("failed", 500, "unreadable"))?;
        Ok((name.to_owned(), Version::parse(version)))
    }

    fn install(&self) -> Result<(), Refusal> {
        let (_, version) = self.holds()?;
        let mut world = self.of.0.lock().unwrap();
        world.installs += 1;
        world.mute |= world.mute_after;
        if std::mem::take(&mut world.fail) {
            if let Some(half) = world.half {
                world.installed = Some(half);
            }
            return Err(refusal("failed", 500, "boom"));
        }
        world.installed = match &world.lands {
            Some(State::Absent) => None,
            Some(State::Present(v)) => *v,
            None => version,
        };
        Ok(())
    }
}

impl SystemFormat for Pretend {
    fn state(&self, _: &PackageName) -> Result<State, Refusal> {
        let world = self.0.lock().unwrap();
        if world.mute {
            return Err(refusal("failed", 500, "mute"));
        }
        Ok(world
            .installed
            .map_or(State::Absent, |v| State::Present(Some(v))))
    }

    fn prepare<'a>(
        &'a self,
        _: &PackageName,
        bytes: &[u8],
    ) -> Result<Box<dyn Prepared + 'a>, Refusal> {
        self.0.lock().unwrap().waiting += 1;
        Ok(Box::new(File {
            of: self,
            text: String::from_utf8_lossy(bytes).into_owned(),
        }))
    }

    fn remove(&self, _: &PackageName) -> Result<(), Refusal> {
        let mut world = self.0.lock().unwrap();
        world.removes += 1;
        if std::mem::take(&mut world.fail) {
            return Err(refusal("failed", 500, "boom"));
        }
        if !world.deaf {
            world.installed = None;
        }
        Ok(())
    }
}

pub struct Bench {
    pub object: Native<Pretend>,
    pub shelf: Arc<Shelf>,
    pub system: Pretend,
}

impl Bench {
    pub fn new() -> Self {
        let shelf = Arc::new(Shelf::default());
        let system = Pretend::default();
        let object = Native::new(system.clone(), Arc::clone(&shelf) as Arc<dyn Stage>);
        Self {
            object,
            shelf,
            system,
        }
    }

    pub fn set(&self, change: impl FnOnce(&mut World)) {
        change(&mut self.system.0.lock().unwrap());
    }

    pub fn world<T>(&self, read: impl FnOnce(&World) -> T) -> T {
        read(&self.system.0.lock().unwrap())
    }

    pub fn fact(&self) -> Option<State> {
        self.object.replaced(&PackageName::new("tasks").unwrap())
    }

    pub fn send(&self, key: &str, record: &str, args: &[(&str, &str)]) -> Result<Applied, Refusal> {
        let mut command = Command::new("Package", "Update", key).on(record);
        for (path, text) in args {
            command = command.arg(path, text);
        }
        run(&self.object, &stamped(command))
    }

    /// `package.update` of `tasks` to `version` with a file that holds `file`; the error is the detail of the refusal.
    pub fn place(&self, version: &str, file: &str) -> Result<(), String> {
        let digest = self.shelf.put(file.as_bytes()).verified().digest().clone();
        let args = [("version", version), ("digest", digest.as_str())];
        self.send("package.update", "tasks", &args)
            .map(|_| ())
            .map_err(|r| r.detail)
    }

    pub fn update(&self, version: &str) -> Result<(), String> {
        self.place(version, &format!("tasks|{version}"))
    }

    pub fn restore(&self, previous: Option<&str>) -> Result<(), String> {
        let args: Vec<_> = previous.iter().map(|v| ("version", *v)).collect();
        self.send("package.restore", "tasks", &args)
            .map(|_| ())
            .map_err(|r| r.detail)
    }
}

pub fn stamped(command: Command) -> Stamped {
    let who = Who::from_connection(
        Caller::Connection {
            system_id: "1000".into(),
            system_name: None,
        },
        Actor::Person,
        sample(),
    );
    command.stamped_by_connection(who, Utc::from_millis(0))
}

impl Subject for Bench {
    fn packages(&self) -> &dyn Packages {
        &self.object
    }

    fn offer(&self, name: &PackageName, version: Version) -> Digest {
        let file = format!("{}|{version}", name.as_str());
        self.shelf.put(file.as_bytes()).verified().digest().clone()
    }

    fn fail_next_switch(&self) {
        self.set(|w| w.fail = true);
    }

    fn jam_keeping(&self) -> bool {
        false
    }

    fn ignore_removals(&self) -> bool {
        self.set(|w| w.deaf = true);
        true
    }
}
