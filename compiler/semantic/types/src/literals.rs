//! Allocation-free decimal magnitude scanning for lexer-approved integer spellings.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecimalMagnitude {
    Value(u128),
    TooLarge,
}

/// Parses decimal digits while skipping the lexer-approved underscore separators.
#[must_use]
pub fn decimal_magnitude(spelling: &str) -> DecimalMagnitude {
    let mut value = 0_u128;
    let mut saw_digit = false;
    for byte in spelling.bytes() {
        if byte == b'_' {
            continue;
        }
        if !byte.is_ascii_digit() {
            return DecimalMagnitude::TooLarge;
        }
        saw_digit = true;
        let Some(next) = value
            .checked_mul(10)
            .and_then(|current| current.checked_add(u128::from(byte - b'0')))
        else {
            return DecimalMagnitude::TooLarge;
        };
        value = next;
    }
    if saw_digit {
        DecimalMagnitude::Value(value)
    } else {
        DecimalMagnitude::TooLarge
    }
}
