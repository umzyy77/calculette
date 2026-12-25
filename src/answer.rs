//! A result as it is shown.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Signed, Zero, pow};

use crate::Error;
use crate::number::{shifted, ten};
use crate::real::Real;

/// Decimals shown, or digits that count for a number below one.
const DIGITS: usize = 10;
/// Digits known past the last one shown, so that it is rounded the right way:
/// the "table maker's dilemma".
const SPARE: usize = 20;
/// Digits of a whole number shown at most: a longer one is a power of ten.
const WHOLE_MAX: usize = 40;

/// The result of a calculation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    text: String,
    exact: bool,
    days: i64,
}

impl Answer {
    pub(crate) fn new(text: String, exact: bool) -> Self {
        Self {
            text,
            exact,
            days: 0,
        }
    }

    pub(crate) fn followed_by(mut self, unit: &str) -> Self {
        self.text.push_str(unit);
        self
    }

    pub(crate) fn days_later(mut self, days: i64) -> Self {
        self.days = days;
        self
    }

    /// The number and its unit, with a point for the decimals: `41.84 km`. A
    /// time of day is without its [`days`](Self::days).
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether no digit was left out.
    #[must_use]
    pub fn is_exact(&self) -> bool {
        self.exact
    }

    /// How many midnights a time of day has passed: 1 for the next day, -1
    /// for the day before.
    #[must_use]
    pub fn days(&self) -> i64 {
        self.days
    }
}

/// `= 41.84 km`, `≈ 0.3333333333` or `= 07:40 +1 d`.
impl std::fmt::Display for Answer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", if self.exact { '=' } else { '≈' }, self.text)?;
        if self.days != 0 {
            write!(f, " {:+} d", self.days)?;
        }
        Ok(())
    }
}

/// The digits of `amount`, all of them certain but for the last one, which is
/// rounded.
pub(crate) fn digits(amount: &Real) -> Result<Answer, Error> {
    let size = amount.value.abs();
    let nothing = BigRational::new(BigInt::from(1), pow(BigInt::from(10), 40));
    if amount.may_be_zero() {
        return if amount.error < nothing {
            Ok(Answer::new("0".to_owned(), amount.is_exact()))
        } else {
            Err(Error::Imprecise)
        };
    }
    let before = tens(&size);
    let places = if before > 0 {
        DIGITS
    } else {
        DIGITS + before.unsigned_abs()
    };
    let long = usize::try_from(before).is_ok_and(|before| before > WHOLE_MAX);
    let last = if long {
        ten(before.unsigned_abs() - DIGITS)
    } else {
        ten(places).recip()
    };
    if &amount.error * ten(SPARE) >= last {
        return Err(Error::Imprecise);
    }
    if long || places > WHOLE_MAX {
        return Ok(scientific(amount, before));
    }
    let shown = (&size * ten(places)).round();
    let exact = amount.is_exact_at(&shown, places);
    let written = format!(
        "{:0>width$}",
        shown.to_integer().to_string(),
        width = places + 1
    );
    let (whole, decimals) = written.split_at(written.len() - places);
    let decimals = decimals.trim_end_matches('0');
    let sign = if amount.value.is_negative() { "-" } else { "" };
    let point = if decimals.is_empty() { "" } else { "." };
    Ok(Answer::new(
        format!("{sign}{whole}{point}{decimals}"),
        exact,
    ))
}

impl Real {
    /// Whether `shown`, its digits with `places` decimals, is all of it.
    fn is_exact_at(&self, shown: &BigRational, places: usize) -> bool {
        self.is_exact() && self.value.abs() * ten(places) == *shown
    }
}

/// How many digits come before the point; for a number below one, minus how
/// many zeros come after it.
fn tens(size: &BigRational) -> isize {
    let length = |whole: &BigInt| isize::try_from(whole.to_string().len()).unwrap_or(isize::MAX);
    let whole = size.to_integer();
    if !whole.is_zero() {
        return length(&whole);
    }
    1 - length(&size.recip().ceil().to_integer()).max(1)
        + isize::from(is_power_of_ten(&size.recip().ceil().to_integer()))
}

fn is_power_of_ten(whole: &BigInt) -> bool {
    let text = whole.to_string();
    text.len() > 1 && text.starts_with('1') && text.trim_end_matches('0').len() == 1
}

/// `7.257415615e306`.
fn scientific(amount: &Real, before: isize) -> Answer {
    let value = &amount.value;
    let mut power = before - 1;
    let shift = isize::try_from(DIGITS).unwrap_or_default() - 1 - power;
    let shifted = shifted(&value.abs(), shift);
    let rounded = shifted.round();
    let exact = amount.is_exact() && rounded == shifted;
    let mut text = rounded.to_integer().to_string();
    if text.len() > DIGITS {
        power += 1;
    }
    let decimals = text.split_off(1);
    let decimals = decimals.trim_end_matches('0');
    let point = if decimals.is_empty() { "" } else { "." };
    let sign = if value.is_negative() { "-" } else { "" };
    Answer::new(format!("{sign}{text}{point}{decimals}e{power}"), exact)
}
