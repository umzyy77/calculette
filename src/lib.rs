//! An exact calculator with units that knows no language, only the symbols of
//! science: those of the SI, ISO 80000, ISO 8601 for the times of day, ISO
//! 4217 for the currencies and UCUM for the customary units.
//!
//! Numbers are fractions, never floating point: `0.1 + 0.2` is `0.3`. A root
//! or a sine carries how far it may be from the true one, and a result whose
//! digits are not certain is refused. So is what reads in two ways: this
//! crate never guesses.
//!
//! ```
//! use calculette::{Notation, calculate};
//!
//! let answer = calculate("437 km / 5 h", Notation::Strict, &[])?;
//! assert_eq!(answer.to_string(), "= 87.4 km/h");
//!
//! let answer = calculate("23:40/7:15", Notation::Strict, &[])?;
//! assert_eq!(answer.text(), "7 h 35 min");
//!
//! // 3500 or 3.5?
//! assert!(calculate("3.500 * 2", Notation::Strict, &[]).is_err());
//! assert_eq!(calculate("3.500 * 2", Notation::Comma, &[])?.text(), "7000");
//!
//! // The words of a language are the application's.
//! let words = [("heures", "h"), ("en", "→"), ("millions", "e6")];
//! assert_eq!(calculate("2 heures en min", Notation::Comma, &words)?.text(), "120 min");
//! # Ok::<(), calculette::Error>(())
//! ```

mod answer;
mod error;
mod lexer;
mod number;
mod parser;
mod real;
mod unit;
mod value;

pub use answer::Answer;
pub use error::{Error, Undefined};

/// Words of a language, or other signs, and the symbols each stands for:
/// `("hours", "h")`, `("divided by", "/")`, `("% of", "% ·")`, `("million",
/// "e6")`, `("from", "")`. They are read in any case but for a letter
/// alone, the longest first, and before the symbols.
pub type Words<'a> = [(&'a str, &'a str)];

/// How to read a number whose only sign comes before three digits, such as
/// `3.500` or `2,500`. Any other number reads in one way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Notation {
    /// Refused: [`Error::Ambiguous`].
    #[default]
    Strict,
    /// The point sets the decimals apart: `3.500` is 3.5, `2,500` is 2500.
    Point,
    /// The comma sets the decimals apart: `3.500` is 3500, `2,500` is 2.5.
    Comma,
}

impl Notation {
    /// The sign before the decimals, when it is known.
    const fn decimal(self) -> Option<char> {
        match self {
            Self::Strict => None,
            Self::Point => Some('.'),
            Self::Comma => Some(','),
        }
    }
}

/// Works out `text`, such as `17 % · 2349` or `26 mi → km`, `words` read as
/// the symbols they stand for.
///
/// # Errors
///
/// [`Error`], which says why there is no result, or how to write the
/// calculation so that it reads in one way.
pub fn calculate(text: &str, notation: Notation, words: &Words) -> Result<Answer, Error> {
    let text = text.trim().trim_end_matches(['=', '?', ' ']);
    parser::answer(&lexer::tokens(text, notation, words)?)
}
