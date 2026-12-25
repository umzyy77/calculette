//! The numbers as people write them: `1250.5`, `1 250,5`, `1.250.000`.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Num, Zero, pow};

use crate::{Error, Notation};

/// The value of `text`, digits with points, commas and spaces between them.
/// A single sign before three digits is the only one that reads two ways:
/// `notation` settles it, or refuses it.
pub(crate) fn read(text: &str, notation: Notation) -> Result<BigRational, Error> {
    let unclear = || Error::Number(text.trim().to_owned());
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let signs: Vec<char> = compact.chars().filter(|c| !c.is_ascii_digit()).collect();
    let groups: Vec<&str> = compact.split(['.', ',']).collect();
    let spaced = compact.len() < text.len();
    let mark = match signs.as_slice() {
        [sign] => {
            let either = !spaced && are_thousands(&groups);
            match notation.decimal() {
                _ if !either => Some(*sign),
                Some(decimal) => (*sign == decimal).then_some(*sign),
                None => {
                    let short = compact.trim_end_matches('0').trim_end_matches(*sign);
                    return Err(Error::Ambiguous(groups.concat(), short.replace(',', ".")));
                }
            }
        }
        [first, .., last] if first != last => Some(*last),
        _ => None,
    };
    let (whole, decimals) = match mark {
        Some(mark) => compact.split_once(mark).ok_or_else(unclear)?,
        None => (compact.as_str(), ""),
    };
    if decimals.contains(['.', ',']) {
        return Err(unclear());
    }
    let thousands: Vec<&str> = whole.split(['.', ',']).collect();
    if thousands.len() > 1 && !are_thousands(&thousands) {
        return Err(unclear());
    }
    let digits = thousands.concat() + decimals;
    let value = BigInt::from_str_radix(&digits, 10).map_err(|_not_digits| unclear())?;
    Ok(BigRational::new(
        value,
        pow(BigInt::from(10), decimals.len()),
    ))
}

/// Whether `groups` are those of a number whose thousands are apart.
fn are_thousands(groups: &[&str]) -> bool {
    groups.split_first().is_some_and(|(first, rest)| {
        (1..=3).contains(&first.len())
            && !first.starts_with('0')
            && rest.iter().all(|group| group.len() == 3)
    })
}

/// The value of a constant of this crate, `1609.344` or `5/9`.
pub(crate) fn constant(text: &str) -> BigRational {
    let part =
        |text: &str| read(text, Notation::Point).unwrap_or_else(|_never| BigRational::zero());
    match text.split_once('/') {
        Some((over, under)) => part(over) / part(under),
        None => part(text),
    }
}

/// Ten to the `power`.
pub(crate) fn ten(power: usize) -> BigRational {
    pow(BigInt::from(10), power).into()
}

/// A whole number.
pub(crate) fn whole(value: impl Into<BigInt>) -> BigRational {
    value.into().into()
}

/// `value` with its point moved `power` digits to the right.
pub(crate) fn shifted(value: &BigRational, power: isize) -> BigRational {
    let size = ten(power.unsigned_abs());
    if power < 0 {
        value / size
    } else {
        value * size
    }
}
