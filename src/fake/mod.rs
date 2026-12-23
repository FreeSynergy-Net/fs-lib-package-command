//! Test equipment (feature `fake`, off by default): the conformance run every format makes and a stage that vouches for
//! any bytes. Neither ever belongs in a program.

mod collecting;
mod meanwhile;
mod origin_rules;
mod rules;
mod run;
mod sender;
mod several;
mod shelf;

pub use collecting::Collecting;
pub use origin_rules::{OriginCase, check_package_origin};
pub use rules::{Report, Subject, conformance};
pub use run::command;
pub use several::transaction_conformance;
pub use shelf::Shelf;
