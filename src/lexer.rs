//! The words, signs and numbers of a calculation.

use num_rational::BigRational;

use crate::number::{shifted, whole};
use crate::{Error, Notation, number};

/// One piece of a calculation.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Token {
    /// A number.
    Number(BigRational),
    /// `8:40`, in hours.
    Clock(BigRational),
    /// A unit, a function, a constant, or a word between two of them.
    Word(String),
    /// `+ - * / · ^ ! % ( ) ;`.
    Sign(char),
}

/// Characters of a calculation at most.
const LENGTH_MAX: usize = 500;
/// The largest power of ten written `1e300`.
const POWER_MAX: usize = 1_000;

/// The smallest part written `1/16 inch`: beyond, it may be a division.
const PART_MAX: u8 = 16;

/// The functions of several values, where a comma separates them.
const OF_SEVERAL: [&str; 4] = ["min", "max", "round", "arrondi"];

/// The words that are signs.
const SPOKEN: [(&str, char); 8] = [
    ("plus", '+'),
    ("moins", '-'),
    ("minus", '-'),
    ("fois", '*'),
    ("times", '*'),
    ("per", '/'),
    ("par", '/'),
    ("over", '/'),
];

/// The pieces of `text`.
pub(crate) fn tokens(text: &str, notation: Notation) -> Result<Vec<Token>, Error> {
    (text.chars().count() <= LENGTH_MAX).ok_or(Error::TooLarge)?;
    let notation = settled(text, notation);
    let mut found = Vec::new();
    // Of each open parenthesis, whether it holds the values of a function.
    let mut lists = Vec::new();
    let mut rest = text.trim_start();
    while let Some(first) = rest.chars().next() {
        let taken = if let Some((part, length)) = part_of_unit(rest, found.last()) {
            found.push(Token::Number(part));
            length
        } else if rest.starts_with("0x") || rest.starts_with("0X") {
            // 16 for a programmer, nothing for the others.
            return Err(Error::Number(rest.chars().take(8).collect()));
        } else if first.is_ascii_digit() || (first == '.' && digits(after(rest, 1)) > 0) {
            let list = lists.last().copied().unwrap_or(false);
            number_or_clock(rest, notation, list, &mut found)?
        } else if first.is_alphabetic() || "°€$£'’′\"″".contains(first) {
            word(rest, first, &mut found)
        } else {
            match first {
                '(' => lists.push(matches!(found.last(), Some(Token::Word(name)) if OF_SEVERAL.contains(&name.to_lowercase().as_str()))),
                ')' => {
                    lists.pop();
                }
                _ => {}
            }
            sign(rest, first, &mut found)?
        };
        rest = after(rest, taken).trim_start();
    }
    Ok(found)
}

/// `notation`, unless a number of `text` is written the other way: beside
/// `1.250.000`, `897.000` reads in two ways whatever the language.
fn settled(text: &str, notation: Notation) -> Notation {
    let apart = |sign: char| {
        text.split(|c: char| !c.is_ascii_digit() && c != sign)
            .any(|number| number.matches(sign).count() > 1)
    };
    if notation.decimal().is_some_and(apart) {
        Notation::Strict
    } else {
        notation
    }
}

/// `text` without its first `bytes`.
fn after(text: &str, bytes: usize) -> &str {
    text.get(bytes..).unwrap_or_default()
}

/// `1/2` in `1/2 cup`: a part of one, written in one piece before a word, is a
/// number. Not after a sign that would take its numerator alone: `10 / 1/2 h`.
fn part_of_unit(text: &str, before: Option<&Token>) -> Option<(BigRational, usize)> {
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
            BigRational::new(part.into(), whole.into()),
            top.len() + 1 + length,
        )
    })
}

/// How many digits begin `text`.
fn digits(text: &str) -> usize {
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

/// Reads a number, `1e5` included, or `8:40`.
fn number_or_clock(
    text: &str,
    notation: Notation,
    list: bool,
    found: &mut Vec<Token>,
) -> Result<usize, Error> {
    let length = number_length(text, !list || notation == Notation::Comma);
    let (written, rest) = text.split_at(length);
    if is_date(text) {
        return Err(Error::Date);
    }
    if rest.starts_with(':') {
        return clock(text, found);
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
    found.push(Token::Number(shifted(&value, power)));
    Ok(taken)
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
fn clock(text: &str, found: &mut Vec<Token>) -> Result<usize, Error> {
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
    found.push(Token::Clock(BigRational::new(seconds.into(), 3600.into())));
    Ok(written.len())
}

/// Reads a word, and the power that `m2` or `cm3` ends with.
fn word(text: &str, first: char, found: &mut Vec<Token>) -> usize {
    let mark = match first {
        '\'' | '’' | '′' => Some("ft"),
        '"' | '″' => Some("in"),
        '€' | '$' | '£' => text.get(..first.len_utf8()),
        _ => None,
    };
    if let Some(mark) = mark {
        found.push(Token::Word(mark.to_owned()));
        return first.len_utf8();
    }
    let mut length = first.len_utf8()
        + after(text, first.len_utf8())
            .find(|c: char| !c.is_alphabetic())
            .unwrap_or(text.len() - first.len_utf8());
    let name = text.get(..length).unwrap_or_default();
    let count = digits(after(text, length));
    let figures = text.get(length..length + count).unwrap_or_default();
    let lower = name.to_lowercase();
    if lower == "log" && (figures == "10" || figures == "2") {
        found.push(Token::Word(lower + figures));
        return length + count;
    }
    let next = after(text, length).trim_start();
    if lower == "x"
        && matches!(
            found.last(),
            Some(Token::Number(_) | Token::Sign(')' | '%'))
        )
        && next.starts_with(|c: char| c.is_ascii_digit() || c == '(')
    {
        found.push(Token::Sign('*'));
        return length;
    }
    if (lower == "divisé" || lower == "divided")
        && (next.starts_with("par ") || next.starts_with("by "))
    {
        found.push(Token::Sign('/'));
        return text.len() - next.len() + if next.starts_with("par") { 3 } else { 2 };
    }
    if let Some((_, sign)) = SPOKEN.iter().find(|(spoken, _)| *spoken == lower) {
        found.push(Token::Sign(*sign));
        return length;
    }
    found.push(Token::Word(name.to_owned()));
    if (figures == "2" || figures == "3") && name.ends_with(['m', 't', 'n', 's']) {
        found.extend([
            Token::Sign('^'),
            Token::Number(whole(if figures == "2" { 2 } else { 3 })),
        ]);
        length += count;
    }
    length
}

/// Reads a sign.
fn sign(text: &str, first: char, found: &mut Vec<Token>) -> Result<usize, Error> {
    if text.starts_with("**") {
        found.push(Token::Sign('^'));
        return Ok(2);
    }
    if text.starts_with("->") {
        found.push(Token::Word("to".to_owned()));
        return Ok(2);
    }
    let token = match first {
        '+' | '-' | '*' | '/' | '^' | '!' | '%' | '(' | ')' | ';' => Token::Sign(first),
        ',' => Token::Sign(';'),
        '−' | '–' => Token::Sign('-'),
        '×' => Token::Sign('*'),
        '·' | '⋅' => Token::Sign('·'),
        '÷' => Token::Sign('/'),
        '→' => Token::Word("to".to_owned()),
        '²' | '³' => {
            found.push(Token::Sign('^'));
            Token::Number(whole(if first == '²' { 2 } else { 3 }))
        }
        '√' => Token::Word("sqrt".to_owned()),
        _ => return Err(Error::Unexpected(first.to_string())),
    };
    found.push(token);
    Ok(first.len_utf8())
}
