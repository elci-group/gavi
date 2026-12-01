//! Which GVI-O span codes can be named as a geometric responsibility
//! (GAVI-ELIG-001).
//!
//! Eligible and conditional spans charge only their parameters, independent
//! of run length. `LITERAL` charges the stored payload. Unknown codes are
//! not a responsibility. Overflow stays an error: no wrapping, no saturation.
//! This record does not change operative bytes or move work onto a device.

/// Whether an operative span can be named.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Class {
    /// Closed-form numeric result (`i64`) with a fixed memory bound.
    Eligible,
    /// Exact arithmetic whose result is text, not an `i64`.
    Conditional,
    /// Stored values, or an op this record does not know.
    Ineligible,
}

/// Classification of one operative op code.
///
/// `fixed_memory` is set only for [`Class::Eligible`] and
/// [`Class::Conditional`]: the charge is the span parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Responsibility {
    /// Wire op code. Known codes are 0 `LITERAL` through 4 `NUMBERED`.
    pub op: u8,
    /// Eligibility class for `op`.
    pub class: Class,
    /// `LITERAL`, `CONST`, `LINE`, `RATIO`, `NUMBERED`, or `UNKNOWN`.
    pub name: &'static str,
    /// Parameters only, not the run length and not a stored payload.
    pub fixed_memory: bool,
}

/// Classify `op`. Codes other than 0..=4 are ineligible and named `UNKNOWN`.
pub fn classify(op: u8) -> Responsibility {
    let (class, name, fixed_memory) = match op {
        0 => (Class::Ineligible, "LITERAL", false),
        1 => (Class::Eligible, "CONST", true),
        2 => (Class::Eligible, "LINE", true),
        3 => (Class::Eligible, "RATIO", true),
        4 => (Class::Conditional, "NUMBERED", true),
        _ => (Class::Ineligible, "UNKNOWN", false),
    };
    Responsibility {
        op,
        class,
        name,
        fixed_memory,
    }
}

#[cfg(test)]
mod tests {
    use super::{classify, Class};

    fn assert_row(op: u8, class: Class, name: &str, fixed_memory: bool) {
        let record = classify(op);
        assert_eq!(record.op, op);
        assert_eq!(record.class, class);
        assert_eq!(record.name, name);
        assert_eq!(record.fixed_memory, fixed_memory);
    }

    #[test]
    fn known_codes_match_the_table() {
        assert_row(0, Class::Ineligible, "LITERAL", false);
        assert_row(1, Class::Eligible, "CONST", true);
        assert_row(2, Class::Eligible, "LINE", true);
        assert_row(3, Class::Eligible, "RATIO", true);
        assert_row(4, Class::Conditional, "NUMBERED", true);
    }

    #[test]
    fn unknown_codes_are_ineligible() {
        assert_row(5, Class::Ineligible, "UNKNOWN", false);
        assert_row(255, Class::Ineligible, "UNKNOWN", false);
    }

    #[test]
    fn fixed_memory_follows_eligible_and_conditional() {
        for op in 0..=u8::MAX {
            let record = classify(op);
            let fixed = matches!(record.class, Class::Eligible | Class::Conditional);
            assert_eq!(record.fixed_memory, fixed, "op {op}");
            if op > 4 {
                assert_eq!(record.class, Class::Ineligible);
                assert_eq!(record.name, "UNKNOWN");
            }
        }
    }
}
