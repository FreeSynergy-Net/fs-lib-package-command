//! What a package command of the os contract means, and the rules that hold around it.
//! Pattern: Command (one object per key) + Template Method ([`Packages`] and, for formats the system keeps, [`Native`]).
//!
//! One responsibility: the command. The door (record, arguments), the proof of the bytes, the way back (only to what the
//! last switch replaced) and, for a system package, that the file is what the command names. A format fills [`Packages`]
//! and hands its commands to [`run`]: several packages noted under one name and applied by one `package.commit`, bound to
//! the connection the contract says the sender came over (the rules of `object::os`).
//! Not here: any format, any program start, any file or path, whether an object fits a host, catalog or signature decisions.
#![deny(missing_docs)]
#![allow(clippy::result_large_err)] // the refusal of the contract, returned as it is

mod commit;
mod door;
mod functions;
mod launch;
mod native;
mod origin;
mod packages;
mod refusal;
mod running;
mod transaction;
pub mod windows_name;

#[cfg(feature = "fake")]
pub mod fake;

pub use functions::{run, serves};
pub use launch::Launch;
pub use native::{Native, Prepared, SystemFormat, Together};
pub use origin::{Fingerprint, KeyId, Origin, RepoId, SignatureClaim};
pub use packages::{Order, Packages, State};
pub use refusal::{failed, refusal};
pub use running::Running;
pub use transaction::{Bounds, Transactions};
