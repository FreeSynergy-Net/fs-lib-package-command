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

/// The longest detail a `failed` refusal carries, in bytes (the tool output of a failed run can be large; the person needs the reason, not the log).
pub const DETAIL_MAX: usize = 256;

/// What marks a cut detail.
const CUT_MARK: &str = "...";

/// Characters that reorder or hide text on a screen or in a log: the zero-width and direction marks, the embeddings and isolates, the Arabic letter mark and the byte order mark.
fn hides(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{061C}' | '\u{FEFF}' | '\u{2028}' | '\u{2029}')
}

/// The detail without control and direction characters (foreign text, e.g. the output of a tool, must not steer the caller's screen or log).
fn plain(detail: &str) -> String {
    detail
        .chars()
        .filter_map(|c| match c {
            // a line break or a tab only separates: one space keeps the words of two stderr lines apart
            '\n' | '\r' | '\t' => Some(' '),
            c if c.is_control() || hides(c) => None,
            c => Some(c),
        })
        .collect()
}

/// The detail cut so that the whole text, with the `...` that marks a cut, is at most [`DETAIL_MAX`] bytes (at a character border).
fn bounded(detail: &str) -> String {
    let detail = plain(detail);
    let detail = detail.as_str();
    if detail.len() <= DETAIL_MAX {
        return detail.to_owned();
    }
    let mut end = DETAIL_MAX - CUT_MARK.len();
    while !detail.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{CUT_MARK}", &detail[..end])
}

/// A run that failed, with the reason that may be told (at most [`DETAIL_MAX`] bytes; the refusal goes to the caller only).
#[must_use]
pub fn failed(detail: &str) -> Refusal {
    refusal("failed", FAILED, &bounded(detail))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_detail_is_cut_at_a_character_border_and_a_short_one_stays() {
        assert_eq!(bounded("not-as-asked"), "not-as-asked");
        let long = "ä".repeat(DETAIL_MAX);
        let cut = bounded(&long);
        assert!(cut.len() <= DETAIL_MAX);
        assert!(cut.ends_with("..."));
        assert!(cut.is_char_boundary(cut.len() - CUT_MARK.len()));
        assert_eq!(bounded(&"x".repeat(DETAIL_MAX)).len(), DETAIL_MAX);
    }

    #[test]
    fn a_detail_with_an_escape_sequence_and_a_carriage_return_comes_out_clean_and_within_the_limit()
    {
        let dirty = format!("\u{1b}[2J\u{1b}[31mfailed\r{}", "z".repeat(400));
        let clean = bounded(&dirty);
        assert!(!clean.chars().any(char::is_control), "{clean:?}");
        assert!(clean.len() <= DETAIL_MAX);
        assert!(clean.starts_with("[2J[31mfailed "));
        assert!(clean.ends_with("..."));
    }

    #[test]
    fn control_and_direction_characters_are_stripped_before_the_cut() {
        assert_eq!(
            bounded(
                "a\u{1b}[31mb\nc\td\u{202E}e\u{200B}f\u{FEFF}g\u{2066}h\u{061C}\u{2028}i\u{2029}j"
            ),
            "a[31mb c defghij"
        );
        let long = format!("{}{}", "\u{202E}".repeat(300), "y".repeat(10));
        assert_eq!(bounded(&long), "y".repeat(10));
    }
}
