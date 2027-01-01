//! Iterative checks on JSON bytes before parsing.

use std::fmt;

/// A refusal from [`check_nesting`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NestingError {
    /// The first opening bracket or brace past the inclusive limit.
    TooDeep { depth: usize, limit: usize },
    /// The input ended before a complete value was found.
    Incomplete,
    /// A closing bracket or brace appeared with no container open.
    UnexpectedClose,
}

impl fmt::Display for NestingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooDeep { depth, limit } => write!(
                f,
                "JSON nesting reaches depth {depth}. The maximum depth is {limit}."
            ),
            Self::Incomplete => f.write_str("The JSON input is incomplete."),
            Self::UnexpectedClose => {
                f.write_str("The JSON input closes an array or object when none is open.")
            }
        }
    }
}

impl std::error::Error for NestingError {}

/// Return the peak number of open arrays and objects, stopping at the first
/// depth above `limit`. A scalar has depth zero. A root container has depth one.
///
/// The scan takes linear time and constant space, with no recursion or allocation.
/// It rejects truncated input, including unfinished strings and escapes. Always
/// parse the bytes afterward for syntax and UTF-8 checks. For example, a counter
/// alone cannot distinguish `[}` from `[]`.
///
/// ```
/// use ikigai_fn::json::{check_nesting, NestingError};
///
/// assert_eq!(check_nesting(br#"{"a":["["]}"#, 2), Ok(2));
/// assert_eq!(check_nesting(b"[[]]", 1), Err(NestingError::TooDeep { depth: 2, limit: 1 }));
/// assert_eq!(check_nesting(b"[", 1), Err(NestingError::Incomplete));
/// ```
pub fn check_nesting(bytes: &[u8], limit: usize) -> Result<usize, NestingError> {
    let mut depth = 0usize;
    let mut peak = 0;
    let mut iter = bytes.iter();
    while let Some(byte) = iter.next() {
        match byte {
            b'"' => loop {
                match iter.next() {
                    Some(b'"') => break,
                    Some(b'\\') => {
                        // An escaped quote or backslash has no structural meaning.
                        iter.next().ok_or(NestingError::Incomplete)?;
                    }
                    None => return Err(NestingError::Incomplete),
                    _ => {}
                }
            },
            b'[' | b'{' => {
                depth += 1;
                if depth > limit {
                    return Err(NestingError::TooDeep { depth, limit });
                }
                peak = peak.max(depth);
            }
            b']' | b'}' => {
                depth = depth.checked_sub(1).ok_or(NestingError::UnexpectedClose)?;
            }
            _ => {}
        }
    }

    if depth != 0 {
        return Err(NestingError::Incomplete);
    }

    // An unfinished top-level literal or number has no open container.
    // Complete numbers always end in a digit, even with a fraction or exponent.
    let value = bytes
        .strip_prefix(b"\xef\xbb\xbf")
        .unwrap_or(bytes)
        .trim_ascii();
    match value {
        b"true" | b"false" | b"null" | [.., b']' | b'}' | b'"' | b'0'..=b'9'] => Ok(peak),
        _ => Err(NestingError::Incomplete),
    }
}
