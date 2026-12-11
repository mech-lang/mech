//! Decimal conversions shared by semantic execution and standalone native hosts.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextNumberKind {
    U64,
    I64,
    F64,
}

impl TextNumberKind {
    /// Parses one complete decimal string into its scalar word representation.
    /// A float must have a finite result. Preserve the sign bit of zero.
    pub fn parse_word(self, text: &str) -> Option<u64> {
        match self {
            Self::U64 => parse_decimal_u64(text).ok(),
            Self::I64 => text.parse::<i64>().ok().map(|value| value as u64),
            Self::F64 => text
                .parse::<f64>()
                .ok()
                .filter(|value| value.is_finite())
                .map(f64::to_bits),
        }
    }
}

/// Parses unsigned decimal text without interpreting signs, whitespace or prefixes.
pub fn parse_decimal_u64(text: &str) -> Result<u64, core::num::IntErrorKind> {
    use core::num::IntErrorKind;
    if text.is_empty() {
        return Err(IntErrorKind::Empty);
    }
    let mut value = Some(0u64);
    for digit in text.bytes() {
        if !digit.is_ascii_digit() {
            return Err(IntErrorKind::InvalidDigit);
        }
        value = value.and_then(|n| n.checked_mul(10)?.checked_add(u64::from(digit - b'0')));
    }
    value.ok_or(IntErrorKind::PosOverflow)
}
