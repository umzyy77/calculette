//! The words, signs and numbers of a calculation.

mod figures;
mod vocabulary;

use num_rational::BigRational;

use self::figures::{digits, number_or_clock, part_of_unit};
use self::vocabulary::spoken;
use crate::number::{shifted, whole};
use crate::{Error, Notation, Words};

/// One piece of a calculation.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Token {
    /// A number.
    Number(BigRational),
    /// `8:40`, in hours.
    Clock(BigRational),
    /// A unit, a function or a constant.
    Word(String),
    /// `+ - * / · ^ ! % ( ) ; →`.
    Sign(char),
}

/// Characters of a calculation at most.
const LENGTH_MAX: usize = 500;
/// The largest power of ten written `1e300`.
const POWER_MAX: usize = 1_000;

/// The functions of several values, where a comma separates them.
const OF_SEVERAL: [&str; 3] = ["min", "max", "round"];

/// The pieces of `text`, the application's `words` read as the symbols they
/// stand for.
pub(crate) fn tokens(text: &str, notation: Notation, words: &Words) -> Result<Vec<Token>, Error> {
    (text.chars().count() <= LENGTH_MAX).ok_or(Error::TooLarge)?;
    let mut lexer = Lexer::default();
    lexer.read(text, settled(text, notation), words)?;
    Ok(lexer.found)
}

/// The pieces found so far.
#[derive(Default)]
struct Lexer {
    found: Vec<Token>,
    /// Of each open parenthesis, whether it holds the values of a function.
    lists: Vec<bool>,
}

impl Lexer {
    fn read(&mut self, text: &str, notation: Notation, words: &Words) -> Result<(), Error> {
        let mut rest = text.trim_start();
        while let Some(first) = rest.chars().next() {
            let taken = if let Some((length, symbols)) = spoken(rest, words) {
                self.stands_for(symbols)?;
                length
            } else if let Some((part, length)) = part_of_unit(rest, self.found.last()) {
                self.found.push(part);
                length
            } else if rest.starts_with("0x") || rest.starts_with("0X") {
                // 16 for a programmer, nothing for the others.
                return Err(Error::Number(rest.chars().take(8).collect()));
            } else if first.is_ascii_digit() || (first == '.' && digits(after(rest, 1)) > 0) {
                let list = self.lists.last().copied().unwrap_or(false);
                let (number, length) = number_or_clock(rest, notation, list)?;
                self.found.push(number);
                length
            } else if first.is_alphabetic() || "°′″".contains(first) {
                self.symbol(rest, first)
            } else {
                self.sign(rest, first)?
            };
            rest = after(rest, taken).trim_start();
        }
        Ok(())
    }

    /// Reads the `symbols` of a word; `e6` multiplies the number before.
    fn stands_for(&mut self, symbols: &str) -> Result<(), Error> {
        let power = symbols
            .strip_prefix('e')
            .and_then(|power| power.parse().ok())
            .filter(|power: &isize| power.unsigned_abs() <= POWER_MAX);
        let Some(power) = power else {
            return self.read(symbols, Notation::Point, &[]);
        };
        match self.found.as_mut_slice() {
            // `3^2 million`: of 2, or of 3^2?
            [.., Token::Sign('^'), Token::Number(_)] => {}
            [.., Token::Number(number)] => {
                *number = shifted(number, power);
                return Ok(());
            }
            _ => {}
        }
        Err(Error::Unexpected(symbols.to_owned()))
    }

    /// Reads a unit, a function or a constant, and the power that `m2` or
    /// `cm3` ends with: its length.
    fn symbol(&mut self, text: &str, first: char) -> usize {
        let start = first.len_utf8();
        let length = if "′″".contains(first) {
            start
        } else {
            let rest = after(text, start);
            start + rest.find(|c| !is_letter(c)).unwrap_or(rest.len())
        };
        let name = text.get(..length).unwrap_or_default();
        let end = length + digits(after(text, length));
        let power = match text.get(length..end) {
            Some("10" | "2") if name == "log" => {
                let name = text.get(..end).unwrap_or_default();
                self.found.push(Token::Word(name.to_owned()));
                return end;
            }
            Some("2") => 2,
            Some("3") => 3,
            _ => 1,
        };
        self.found.push(Token::Word(name.to_owned()));
        if power == 1 || !name.ends_with(['m', 't', 'n', 's']) {
            return length;
        }
        self.power(power);
        end
    }

    fn power(&mut self, power: u32) {
        self.found
            .extend([Token::Sign('^'), Token::Number(whole(power))]);
    }

    /// Reads a sign: its length.
    fn sign(&mut self, text: &str, first: char) -> Result<usize, Error> {
        let (sign, length) = match first {
            '*' if text.starts_with("**") => ('^', 2),
            '-' if text.starts_with("->") => ('→', 2),
            _ => (first, first.len_utf8()),
        };
        let sign = match sign {
            '(' => {
                let several = matches!(self.found.last(), Some(Token::Word(name)) if OF_SEVERAL.contains(&name.as_str()));
                self.lists.push(several);
                '('
            }
            ')' => {
                self.lists.pop();
                ')'
            }
            '+' | '-' | '*' | '/' | '^' | '!' | '%' | ';' | '→' | '·' => sign,
            ',' => ';',
            '−' | '–' => '-',
            '×' => '*',
            '⋅' => '·',
            '÷' => '/',
            '²' | '³' => {
                self.power(if sign == '²' { 2 } else { 3 });
                return Ok(length);
            }
            '√' => {
                self.found.push(Token::Word("sqrt".to_owned()));
                return Ok(length);
            }
            _ => return Err(Error::Unexpected(sign.to_string())),
        };
        self.found.push(Token::Sign(sign));
        Ok(length)
    }
}

fn is_letter(c: char) -> bool {
    c.is_alphabetic() || c == '_'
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
