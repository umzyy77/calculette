//! An exact calculator with units that reads French and English.
//!
//! Numbers are fractions, never floating point: `0.1 + 0.2` is `0.3`. A root
//! or a sine carries how far it may be from the true one, and a result whose
//! digits are not certain is refused. So is what reads in two ways: this
//! crate never guesses.
//!
//! ```
//! use calculette::{Notation, calculate};
//!
//! let answer = calculate("437 km / 5 heures", Notation::Strict)?;
//! assert_eq!(answer.to_string(), "= 87.4 km/h");
//!
//! let answer = calculate("2349,90 € + 20 %", Notation::Strict)?;
//! assert_eq!(answer.to_string(), "= 2819.88 €");
//!
//! // 3500 or 3.5?
//! assert!(calculate("3.500 * 2", Notation::Strict).is_err());
//! assert_eq!(calculate("3.500 * 2", Notation::Comma)?.text(), "7000");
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
pub use error::Error;

/// How to read a number whose only sign comes before three digits, such as
/// `3.500` or `2,500`. Any other number reads in one way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Notation {
    /// Refused: [`Error::Ambiguous`].
    #[default]
    Strict,
    /// As in English: `3.500` is 3.5, `2,500` is 2500.
    Point,
    /// As in French: `3.500` is 3500, `2,500` is 2.5.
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

/// Works out `text`, such as `17 % de 2349` or `26 miles to km`.
///
/// # Errors
///
/// [`Error`], which says why there is no result, or how to write the
/// calculation so that it reads in one way.
pub fn calculate(text: &str, notation: Notation) -> Result<Answer, Error> {
    let text = text.trim().trim_end_matches(['=', '?', ' ']);
    parser::answer(&lexer::tokens(text, notation)?)
}
