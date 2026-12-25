//! What begins with a digit: numbers, times of day, and dates, refused.

use num_rational::BigRational;

use super::{POWER_MAX, Token, after};
use crate::number::{self, shifted};
use crate::{Error, Notation};

/// The smallest part written `1/16 inch`: beyond, it may be a division.
const PART_MAX: u8 = 16;

/// `1/2` in `1/2 cup`: a part of one, written in one piece before a word, is a
/// number. Not after a sign that would take its numerator alone: `10 / 1/2 h`.
pub(super) fn part_of_unit(text: &str, before: Option<&Token>) -> Option<(Token, usize)> {
    if matches!(before, Some(Token::Number(_) | Token::Sign('/' | '^'))) {
        return None;
    }
    let (top, rest) = text.split_once('/')?;
    let length = digits(rest);
    let bottom = rest.get(..length)?;
    let next = after(rest, length);
    let (part, whole) = (top.parse::<u8>().ok()?, bottom.parse::<u8>().ok()?);
    let named = next.trim_start().starts_with(char::is_alphabetic) && !next.starts_with(['e', 'E']);
    (0 < part && part < whole && whole <= PART_MAX && named).then(|| {
        (
            Token::Number(BigRational::new(part.into(), whole.into())),
            top.len() + 1 + length,
        )
    })
}

/// How many digits begin `text`.
pub(super) fn digits(text: &str) -> usize {
    text.bytes().take_while(u8::is_ascii_digit).count()
}

/// The length of the number that begins `text`, its thousands included, and
/// its commas when `comma` says they belong to it.
fn number_length(text: &str, comma: bool) -> usize {
    let mut length = digits(text);
    let mut grouped = (1..=3).contains(&length);
    loop {
        let rest = after(text, length);
        let Some(next) = rest.chars().next() else {
            return length;
        };
        let following = digits(after(rest, next.len_utf8()));
        if (next == '.' || (next == ',' && comma)) && following > 0 {
            grouped = false;
        } else if !(next.is_whitespace() && grouped && following == 3) {
            return length;
        }
        length += next.len_utf8() + following;
    }
}

/// Reads a number, `1e5` included, or `8:40`: it, and its length. In a `list`,
/// a comma separates two values.
pub(super) fn number_or_clock(
    text: &str,
    notation: Notation,
    list: bool,
) -> Result<(Token, usize), Error> {
    let length = number_length(text, !list || notation == Notation::Comma);
    let (written, rest) = text.split_at(length);
    if is_date(text) {
        return Err(Error::Date);
    }
    if rest.starts_with(':') {
        return clock(text);
    }
    // `round(2.567,2)`: one number, or two?
    if list && written.contains('.') && written.contains(',') {
        return Err(Error::Number(written.to_owned()));
    }
    let written = if written.starts_with('.') {
        format!("0{written}")
    } else {
        written.to_owned()
    };
    let value = number::read(&written, notation)?;
    let mut power = 0;
    let mut taken = length;
    if let Some(written) = rest.strip_prefix(['e', 'E']) {
        let signed = usize::from(written.starts_with(['+', '-']));
        let count = digits(after(written, signed));
        if count > 0 {
            power = written
                .get(..signed + count)
                .and_then(|size| size.parse::<isize>().ok())
                .filter(|size| size.unsigned_abs() <= POWER_MAX)
                .ok_or(Error::TooLarge)?;
            taken += 1 + signed + count;
        }
    }
    Ok((Token::Number(shifted(&value, power)), taken))
}

/// Whether `text` begins with a date, `2026-12-25` or `25/12/2026`.
fn is_date(text: &str) -> bool {
    let sizes = |sign| -> Vec<usize> { figures(text, sign).split(sign).map(str::len).collect() };
    sizes('-') == [4, 2, 2] || sizes('/') == [2, 2, 4] || sizes('.') == [2, 2, 4]
}

/// The digits that begin `text`, and the `sign` between them.
fn figures(text: &str, sign: char) -> &str {
    let end = text.find(|c: char| !c.is_ascii_digit() && c != sign);
    end.and_then(|end| text.get(..end)).unwrap_or(text)
}

/// Reads `8:40` or `8:40:30`.
fn clock(text: &str) -> Result<(Token, usize), Error> {
    let written = figures(text, ':');
    let unclear = || Error::Number(written.to_owned());
    let mut parts = written.split(':');
    let hours: u32 = parts
        .next()
        .and_then(|part| part.parse().ok())
        .ok_or_else(unclear)?;
    let mut seconds = u64::from(hours) * 3600;
    let mut size = 60;
    for part in parts {
        let value: u64 = part.parse().map_err(|_not_a_number| unclear())?;
        if part.len() != 2 || value >= 60 || size == 0 {
            return Err(unclear());
        }
        seconds += value * size;
        size /= 60;
    }
    let hours = BigRational::new(seconds.into(), 3600.into());
    Ok((Token::Clock(hours), written.len()))
}
