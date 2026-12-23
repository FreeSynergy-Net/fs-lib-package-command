//! Pattern: Test Double - a system format that starts nothing and touches nothing, and the way to send a command.
#![allow(dead_code, clippy::result_large_err)] // each test file uses its part

mod world;

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::sync::{Arc, Mutex};

use fs_kernel_catalogs::software::{PackageName, Version};
use fs_kernel_interfaces::module::{Actor, Applied, Caller, Connection, Context as Who, Refusal};
use fs_kernel_interfaces::object::{Command, Stamped};
use fs_kernel_interfaces::owner::fake::sample;
use fs_kernel_signing::{Digest, Stage, Staged};
use fs_kernel_types::Utc;
use fs_lib_package_command::fake::{Collecting, Shelf, Subject, command};
use fs_lib_package_command::{
    Bounds, Launch, Native, Origin, Packages, Prepared, Running, State, SystemFormat, Together,
    failed, run,
};

/// What the pretended system has and does. The bytes of a pretended package are `name|version`.
#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // switches of a test double, independent of each other
pub struct World {
    /// What is installed under `tasks` or `sample`.
    pub installed: Option<Version>,
    /// What is installed under any other name.
    pub others: BTreeMap<String, Version>,
    /// This many installs go well, the one after fails.
    pub fail_after: Option<usize>,
    /// The system installs several files in one run.
    pub at_once: bool,
    /// Runs with several files.
    pub together_runs: usize,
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
    /// What the system says to "does a program of the package run": `None` says nothing (the format's default).
    pub running: Option<Running>,
    /// Where a package came from, by name (`None`: cannot be asked); a name not here: nothing said.
    pub origins: BTreeMap<String, Option<Origin>>,
    /// The program the system finds for a package; `None`: none.
    pub launch: Option<Launch>,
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
            .ok_or_else(|| failed("unreadable"))?;
        Ok((name.to_owned(), Version::parse(version)))
    }

    fn install(&self) -> Result<(), Refusal> {
        let (name, version) = self.holds()?;
        let mut world = self.of.0.lock().unwrap();
        world.installs += 1;
        world.mute |= world.mute_after;
        world.switch(&name, version)
    }

    fn operand(&self) -> Option<&OsStr> {
        Some(OsStr::new(&self.text))
    }
}

/// The pretended package manager takes the text of a file as its operand.
impl Together for Pretend {
    fn install(&self, files: &[&OsStr]) -> Result<(), Refusal> {
        let mut world = self.0.lock().unwrap();
        world.together_runs += 1;
        for file in files {
            let text = file.to_str().unwrap_or_default();
            let (name, version) = text.split_once('|').unwrap_or_default();
            world.switch(name, Version::parse(version))?;
        }
        Ok(())
    }
}

impl SystemFormat for Pretend {
    fn state(&self, name: &PackageName) -> Result<State, Refusal> {
        let world = self.0.lock().unwrap();
        if world.mute {
            return Err(failed("mute"));
        }
        Ok(world
            .get(name.as_str())
            .map_or(State::Absent, |v| State::Present(Some(v))))
    }

    fn launchable(&self, _: &PackageName) -> Result<Option<Launch>, Refusal> {
        let world = self.0.lock().unwrap();
        if world.mute {
            return Err(failed("mute"));
        }
        Ok(world.launch.clone())
    }

    fn origin(&self, name: &PackageName) -> Result<Origin, Refusal> {
        let world = self.0.lock().unwrap();
        let said = world.origins.get(name.as_str());
        let said = said.map_or(Some(Origin::Unknown), Clone::clone);
        said.filter(|_| !world.mute).ok_or_else(|| failed("mute"))
    }

    fn running(&self, _: &PackageName) -> Result<Running, Refusal> {
        let world = self.0.lock().unwrap();
        if world.mute {
            return Err(failed("mute"));
        }
        Ok(world.running.unwrap_or(Running::Unknown))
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

    fn together(&self) -> Option<&dyn Together> {
        let at_once = self.0.lock().unwrap().at_once;
        at_once.then_some(self as &dyn Together)
    }

    fn remove(&self, name: &PackageName) -> Result<(), Refusal> {
        let mut world = self.0.lock().unwrap();
        world.removes += 1;
        if std::mem::take(&mut world.fail) {
            return Err(failed("boom"));
        }
        if !world.deaf {
            world.put(name.as_str(), None);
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
        Self::bounded(Bounds {
            packages: 8,
            open: 8,
            seconds: 600,
        })
    }

    pub fn bounded(bounds: Bounds) -> Self {
        let shelf = Arc::new(Shelf::default());
        let system = Pretend::default();
        let stage = Arc::clone(&shelf) as Arc<dyn Stage>;
        let object = Native::new(system.clone(), stage).collecting(bounds);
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
        let mut command = command("Update", key).on(record);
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
            .map_err(|r| r.detail().to_owned())
    }

    pub fn update(&self, version: &str) -> Result<(), String> {
        self.place(version, &format!("tasks|{version}"))
    }

    pub fn restore(&self, previous: Option<&str>) -> Result<(), String> {
        let args: Vec<_> = previous.iter().map(|v| ("version", *v)).collect();
        self.send("package.restore", "tasks", &args)
            .map(|_| ())
            .map_err(|r| r.detail().to_owned())
    }
}

fn who() -> Who {
    Who::from_connection(
        Caller::Connection {
            system_id: "1000".into(),
            system_name: None,
        },
        Actor::Person,
        sample(),
    )
}

/// A command whose sender is tied to no connection.
pub fn stamped(command: Command) -> Stamped {
    command.stamped_by_connection(who(), Utc::from_millis(0))
}

/// A command that came over the living connection `from`.
pub fn stamped_over(command: Command, from: &Connection) -> Stamped {
    command.stamped_by_connection(who().over(from), Utc::from_millis(0))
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

impl Collecting for Bench {
    fn fail_after(&self, switched: usize) {
        self.set(|w| w.fail_after = Some(switched));
    }

    fn unstage(&self, digest: &Digest) {
        self.shelf.take(digest);
    }
}
