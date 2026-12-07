//! Test equipment (feature `fake`, off by default): the conformance run every format makes and a stage that vouches for
//! any bytes. Neither ever belongs in a program.

mod rules;
mod run;
mod shelf;

pub use rules::{Report, Subject, conformance};
pub use shelf::Shelf;
