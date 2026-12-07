//! Pattern: Factory Method - the refusals of the os contract are made in one place.

use fs_interfaces::module::Refusal;

/// The refusal `kind` with its status and a short detail.
#[must_use]
pub fn refusal(kind: &str, status: u16, detail: &str) -> Refusal {
    let mut r = Refusal::default();
    r.kind = kind.into();
    r.status = status;
    r.detail = detail.into();
    r
}

pub(crate) fn invalid(detail: &str) -> Refusal {
    refusal("invalid", 400, detail)
}

pub(crate) fn cancelled() -> Refusal {
    refusal("cancelled", 409, "cancelled")
}

pub(crate) fn not_restored() -> Refusal {
    refusal("refused", 409, "not-restored")
}
