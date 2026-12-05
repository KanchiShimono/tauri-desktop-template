//! Base62 keys with a variable-width integer and an optional fraction.
//! Integer steps keep keys short for repeated prepends and appends.

use std::iter;
use std::str::FromStr;

use thiserror::Error;

const DIGITS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
// The smallest integer is only usable as the prefix of a nonempty fraction.
const MIN_INTEGER: &str = "A00000000000000000000000000";

/// A fractional-indexing key. ASCII string order is board order.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct TodoRank(String);

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum TodoRankError {
    #[error("Invalid Todo rank key.")]
    InvalidKey,
    #[error("The left Todo rank must precede the right rank.")]
    InvalidBounds,
}

impl FromStr for TodoRank {
    type Err = TodoRankError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let head = value
            .bytes()
            .next()
            .filter(u8::is_ascii_alphabetic)
            .ok_or(TodoRankError::InvalidKey)?;
        let fraction = value
            .get(integer_length(head)..)
            .ok_or(TodoRankError::InvalidKey)?;
        (value != MIN_INTEGER
            && !fraction.ends_with('0')
            && value.bytes().all(|byte| byte.is_ascii_alphanumeric()))
        .then(|| Self(value.into()))
        .ok_or(TodoRankError::InvalidKey)
    }
}

impl AsRef<str> for TodoRank {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl TodoRank {
    fn parts(&self) -> (&str, &str) {
        self.0.split_at(integer_length(self.0.as_bytes()[0]))
    }

    pub fn between(left: Option<&Self>, right: Option<&Self>) -> Result<Self, TodoRankError> {
        let key = match (left, right) {
            (None, None) => "a0".into(),
            (None, Some(right)) => {
                let (integer, fraction) = right.parts();
                match (integer, fraction) {
                    (MIN_INTEGER, _) => format!("{integer}{}", fraction_between("", fraction)),
                    (_, "") => match adjacent_integer(integer, Step::Previous) {
                        Some(previous) if previous != MIN_INTEGER => previous,
                        _ => format!("{MIN_INTEGER}{}", fraction_after("")),
                    },
                    _ => integer.into(),
                }
            }
            (Some(left), None) => {
                let (integer, fraction) = left.parts();
                adjacent_integer(integer, Step::Next)
                    .unwrap_or_else(|| format!("{integer}{}", fraction_after(fraction)))
            }
            (Some(left), Some(right)) if left >= right => return Err(TodoRankError::InvalidBounds),
            (Some(left), Some(right)) => {
                let (integer, fraction) = left.parts();
                let (upper_integer, upper_fraction) = right.parts();
                match integer == upper_integer {
                    true => format!("{integer}{}", fraction_between(fraction, upper_fraction)),
                    false => adjacent_integer(integer, Step::Next)
                        .filter(|next| next.as_str() < right.as_ref())
                        .unwrap_or_else(|| format!("{integer}{}", fraction_after(fraction))),
                }
            }
        };
        Ok(Self(key))
    }
}

fn integer_length(head: u8) -> usize {
    let origin = match head {
        b'A'..=b'Z' => b'Z',
        _ => b'a',
    };
    usize::from(head.abs_diff(origin)) + 2
}

fn digit_index(byte: u8) -> usize {
    DIGITS.partition_point(|&digit| digit < byte)
}

enum Step {
    Previous,
    Next,
}

fn adjacent_integer(integer: &str, step: Step) -> Option<String> {
    let (edge, fill) = match step {
        Step::Previous => (b'0', 'z'),
        Step::Next => (b'z', '0'),
    };
    let head = integer.as_bytes()[0];
    let digits = &integer.as_bytes()[1..];
    match digits.iter().rposition(|&digit| digit != edge) {
        Some(index) => {
            let digit = digit_index(digits[index]);
            let next = match step {
                Step::Previous => digit - 1,
                Step::Next => digit + 1,
            };
            let mut key = integer[..index + 1].to_owned();
            key.push(DIGITS[next].into());
            key.extend(iter::repeat_n(fill, digits.len() - index - 1));
            Some(key)
        }
        None => {
            let next_head = match (step, head) {
                (Step::Previous, b'A') | (Step::Next, b'z') => return None,
                (Step::Previous, b'a') => b'Z',
                (Step::Next, b'Z') => b'a',
                (Step::Previous, _) => head - 1,
                (Step::Next, _) => head + 1,
            };
            let mut key = char::from(next_head).to_string();
            key.extend(iter::repeat_n(fill, integer_length(next_head) - 1));
            Some(key)
        }
    }
}

// Only the common prefix and the first digit with room between the bounds are needed.
fn fraction_between(left: &str, right: &str) -> String {
    let common = right
        .bytes()
        .zip(left.bytes().chain(iter::repeat(b'0')))
        .take_while(|(upper, lower)| upper == lower)
        .count();
    let mut prefix = right[..common].to_owned();
    let left = left.get(common..).unwrap_or_default();
    let right = &right[common..];
    let lower = digit_index(left.bytes().next().unwrap_or(b'0'));
    let upper = digit_index(right.as_bytes()[0]);
    match (upper - lower, right.len()) {
        (1, 1) => {
            prefix.push(DIGITS[lower].into());
            prefix.push_str(&fraction_after(left.get(1..).unwrap_or_default()));
        }
        (1, _) => prefix.push(DIGITS[upper].into()),
        _ => prefix.push(DIGITS[(lower + upper).div_ceil(2)].into()),
    }
    prefix
}

fn fraction_after(left: &str) -> String {
    let full = left.bytes().take_while(|&digit| digit == b'z').count();
    let mut prefix = left[..full].to_owned();
    let lower = digit_index(left.as_bytes().get(full).copied().unwrap_or(b'0'));
    prefix.push(DIGITS[(lower + DIGITS.len()).div_ceil(2)].into());
    prefix
}

#[cfg(test)]
#[path = "rank_tests.rs"]
mod tests;
