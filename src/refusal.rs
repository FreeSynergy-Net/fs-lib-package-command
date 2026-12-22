//! Pattern: Factory Method - the refusals of the os contract are made in one place.

use fs_kernel_interfaces::module::Refusal;

/// The refusal `kind` with its status and a short detail.
#[must_use]
pub fn refusal(kind: &str, status: u16, detail: &str) -> Refusal {
    Refusal::from_wire(kind, status, detail, None)
}

/// The status of a run that failed or did not do what was asked. 500 is not used: the contract drops the detail of
/// every 500 (it says nothing), and here the detail ("not-put-back: ...") is what the person needs to hear.
const FAILED: u16 = 502;

/// A run that failed, with the reason that may be told.
#[must_use]
pub fn failed(detail: &str) -> Refusal {
    refusal("failed", FAILED, detail)
}

pub(crate) fn invalid(detail: &str) -> Refusal {
    // 422: the word and status of the contract's own `invalid`.
    refusal("invalid", 422, detail)
}

pub(crate) fn cancelled() -> Refusal {
    refusal("cancelled", 409, "cancelled")
}

pub(crate) fn not_restored() -> Refusal {
    refusal("refused", 409, "not-restored")
}
