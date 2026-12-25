//! Why a calculation has no result.

/// Why a calculation has no result, and how to write it instead.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Nothing was written.
    #[error("nothing to calculate")]
    Empty,
    /// Too many signs, parentheses or digits.
    #[error("the calculation is too large")]
    TooLarge,
    /// A number written like no other.
    #[error("the number {0} is not clear: write 1250000 or 2349.90")]
    Number(String),
    /// It reads in two ways.
    #[error("it reads in two ways: write {0} or {1}")]
    Ambiguous(String, String),
    /// Neither a unit, a function nor a constant.
    #[error("unknown word: {0}")]
    Unknown(String),
    /// Something is missing, or in the wrong place.
    #[error("unexpected {0}")]
    Unexpected(String),
    /// The two units do not measure the same thing.
    #[error("{0} and {1} do not measure the same thing")]
    Units(String, String),
    /// Money changes value every day.
    #[error("there is no exchange rate here")]
    ExchangeRate,
    /// An angle without its unit.
    #[error("the angle has no unit: write sin(30°) or sin(30 rad)")]
    Angle,
    /// Two values side by side, `2 (3 + 4)`.
    #[error("a sign is missing before {0}: write * for a product")]
    MissingSign(String),
    /// A temperature that is a reading here, and a difference there.
    #[error("a temperature in °C or °F is only converted, or compared with one in the same unit")]
    Temperature,
    /// `asin(0.5) * 180 / pi`.
    #[error("asin, acos and atan already give degrees")]
    AlreadyDegrees,
    /// `max(3)`, or `max(1,5)` where the comma is the decimal sign.
    #[error("{0} takes other values: write them as in {1}")]
    Arguments(String, &'static str),
    /// A date is not a number.
    #[error("dates are not calculated here")]
    Date,
    /// Division by zero, the root of a negative number.
    #[error("it has no result: {0}")]
    NoResult(&'static str),
    /// Too few digits of the result are certain.
    #[error("the result cannot be known precisely enough")]
    Imprecise,
}
