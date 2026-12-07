//! Pattern: Facade - the one door of every package command: record, arguments, staged bytes. A command is text and is
//! not believed.

use std::fmt::Write as _;
use std::sync::Arc;

use fs_interfaces::module::Refusal;
use fs_interfaces::object::{ARG_DIGEST, ARG_SOURCE, ARG_TRANSACTION, ARG_VERSION, Command};
use fs_kernel_catalogs::software::{PackageName, Version};
use fs_kernel_signing::{Digest, Stage, Staged};
use sha2::Digest as _;

use crate::Order;
use crate::refusal::{cancelled, invalid, refusal};

/// The longest `source` that is taken, in bytes.
const SOURCE_MAX: usize = 2048;

/// The record as a package name; nothing else ever becomes part of a path or of a command line.
pub(crate) fn package(command: &Command) -> Result<PackageName, Refusal> {
    let name = command
        .what
        .record
        .as_deref()
        .ok_or_else(|| invalid("no-record"))?;
    PackageName::new(name)
        .filter(|n| n.as_str() == name)
        .ok_or_else(|| invalid("bad-name"))
}

/// A transaction name: 1 to 64 of `a-z 0-9 -`; it is never part of a path.
fn plain(name: &str) -> Result<&str, Refusal> {
    let fits = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-';
    if (1..=64).contains(&name.len()) && name.bytes().all(fits) {
        Ok(name)
    } else {
        Err(invalid("bad-transaction"))
    }
}

/// The argument `transaction`, if given.
pub(crate) fn transaction(command: &Command) -> Result<Option<&str>, Refusal> {
    arg(command, ARG_TRANSACTION).map(plain).transpose()
}

/// The record of a commit: the transaction name.
pub(crate) fn committed(command: &Command) -> Result<&str, Refusal> {
    let record = command.what.record.as_deref();
    plain(record.ok_or_else(|| invalid("no-record"))?)
}

/// Only the arguments in `known`, each at most once: no reader and writer ever disagree about which one counts, and a
/// misspelled argument is never read as an absent one.
pub(crate) fn only(command: &Command, known: &[&str]) -> Result<(), Refusal> {
    let args = &command.what.args;
    for (i, arg) in args.iter().enumerate() {
        if !known.contains(&arg.path.as_str()) {
            return Err(invalid("unknown-argument"));
        }
        if args[..i].iter().any(|a| a.path == arg.path) {
            return Err(invalid("argument-twice"));
        }
    }
    Ok(())
}

fn arg<'a>(command: &'a Command, path: &str) -> Option<&'a str> {
    let found = command.what.args.iter().find(|a| a.path == path);
    found.map(|a| a.text.as_str())
}

/// The argument `version`, if given.
pub(crate) fn version(command: &Command) -> Result<Option<Version>, Refusal> {
    arg(command, ARG_VERSION)
        .map(|text| Version::parse(text).ok_or_else(|| invalid("bad-version")))
        .transpose()
}

/// The argument `source`; empty when absent.
pub(crate) fn source(command: &Command) -> Result<&str, Refusal> {
    let source = arg(command, ARG_SOURCE).unwrap_or_default();
    if source.len() > SOURCE_MAX || source.chars().any(char::is_control) {
        return Err(invalid("bad-source"));
    }
    Ok(source)
}

/// The argument `digest`.
pub(crate) fn digest(command: &Command) -> Result<Digest, Refusal> {
    let text = arg(command, ARG_DIGEST).ok_or_else(|| invalid("no-digest"))?;
    Digest::parse(text).map_err(|_| invalid("bad-digest"))
}

/// The SHA-256 of `bytes`. The ONE place of this crate that computes a hash (to become `Digest::of` of the contract).
///
/// # Panics
/// Never: a SHA-256 written as hex is a digest.
pub(crate) fn digest_of(bytes: &[u8]) -> Digest {
    let hex = sha2::Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        });
    Digest::parse(&hex).expect("a sha256 in hex")
}

/// What waits under `digest`, proven: the stage is not believed (the proof must be for the hash that was asked) and the
/// bytes that will be used are measured against it.
pub(crate) fn staged(stage: &dyn Stage, digest: &Digest) -> Result<Arc<Staged>, Refusal> {
    let staged = stage
        .staged(digest)
        .ok_or_else(|| refusal("not-found", 404, "not-staged"))?;
    if staged.verified().digest() != digest {
        return Err(refusal("refused", 403, "wrong-proof"));
    }
    if staged.withdrawn() {
        return Err(cancelled());
    }
    if &digest_of(staged.bytes()) != digest {
        return Err(refusal(
            "refused",
            403,
            "the bytes are not the ones that were verified",
        ));
    }
    Ok(staged)
}

/// One `package.install` or `package.update` that passed the door, held until it is used.
pub(crate) struct Checked {
    name: PackageName,
    version: Version,
    source: String,
    staged: Arc<Staged>,
}

impl Checked {
    pub(crate) fn name(&self) -> &PackageName {
        &self.name
    }

    /// What waited on the stage when it was checked.
    pub(crate) fn held(&self) -> Arc<Staged> {
        Arc::clone(&self.staged)
    }

    pub(crate) fn order(&self) -> Order<'_> {
        Order {
            name: &self.name,
            version: self.version,
            staged: &self.staged,
            source: &self.source,
        }
    }
}

/// The WHOLE check of one install command. It changes nothing, so it can be asked again for the same command (a
/// transaction checks every item once more when it is committed).
pub(crate) fn checked(command: &Command, stage: &dyn Stage) -> Result<Checked, Refusal> {
    let name = package(command)?;
    only(
        command,
        &[ARG_VERSION, ARG_DIGEST, ARG_SOURCE, ARG_TRANSACTION],
    )?;
    let version = version(command)?.ok_or_else(|| invalid("no-version"))?;
    let digest = digest(command)?;
    let source = source(command)?.to_owned();
    let staged = staged(stage, &digest)?;
    Ok(Checked {
        name,
        version,
        source,
        staged,
    })
}
