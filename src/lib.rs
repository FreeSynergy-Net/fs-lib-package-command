//! What a package command of the os contract means, and the rules that hold around it.
//! Pattern: Command (one object per key) + Template Method ([`Packages`] and, for formats the system keeps, [`Native`]).
//!
//! One responsibility: the command. The door (record, arguments), the proof of the bytes, the way back (only to what the
//! last switch replaced) and, for a system package, that the file is what the command names. A format fills [`Packages`]
//! and hands its commands to [`run`], or to [`run_on`] when it knows the connection: several packages noted under one
//! name and applied by one `package.commit` (the rules of `object::os`).
//! Not here: any format, any program start, any file or path, whether an object fits a host, catalog or signature decisions.
#![deny(missing_docs)]
#![allow(clippy::result_large_err)] // the refusal of the contract, returned as it is

mod commit;
mod door;
mod functions;
mod native;
mod packages;
mod refusal;
mod transaction;

#[cfg(feature = "fake")]
pub mod fake;

pub use functions::{run, run_on, serves};
pub use native::{Native, Prepared, SystemFormat, Together};
pub use packages::{Order, Packages, State};
pub use refusal::refusal;
pub use transaction::{Bounds, Connection, Transactions};
