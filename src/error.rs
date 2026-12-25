//! Why a calculation has no result.

/// Why a calculation has no result, and how to write it instead.
///
/// It is shown as its name and its values, for a log: the sentence for the
/// user, in their language, is the application's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Nothing was written.
    Empty,
    /// Too many signs, parentheses or digits.
    TooLarge,
    /// A number written like no other: `1.25.3`.
    Number(String),
    /// It reads in two ways: how to write each.
    Ambiguous(String, String),
    /// Neither a unit, a function nor a constant.
    Unknown(String),
    /// This sign or unit cannot be there.
    Unexpected(String),
    /// A number cannot be there.
    UnexpectedNumber,
    /// Something is missing at the end.
    UnexpectedEnd,
    /// A time of day is no quantity: `8:40 * 2` is nothing, `8 h 40 min * 2`
    /// is a duration.
    TimeOfDay,
    /// The two units do not measure the same thing. Empty for a number alone.
    Units(String, String),
    /// Two currencies: their rate changes every day.
    ExchangeRate,
    /// An angle without its unit: `sin(30)` for `sin(30°)`.
    Angle,
    /// Two values side by side, `2 (3 + 4)`: the second.
    MissingSign(String),
    /// A temperature that is a reading here, and a difference there.
    Temperature,
    /// `arcsin(0.5) * 180 / pi`: it gave degrees already.
    AlreadyDegrees,
    /// A function of other values, and an example of it.
    Arguments(String, &'static str),
    /// A date is not a number.
    Date,
    /// Mathematics give it no result.
    Undefined(Undefined),
    /// Too few digits of the result are certain.
    Imprecise,
}

/// What has no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Undefined {
    /// `1 / 0`.
    DivisionByZero,
    /// `(-2)^0.5`.
    PowerOfNegative,
    /// `sqrt(-1)`.
    RootOfNegative,
    /// `ln(0)`.
    LogarithmOfNegative,
    /// `2.5!`.
    FactorialOfPart,
    /// `arcsin(2)`.
    ArcOutOfRange,
    /// `tan(90°)`.
    TangentOfRightAngle,
    /// `(3 m)^0.5`.
    PowerOfUnit,
    /// Below the absolute zero.
    BelowAbsoluteZero,
    /// A number that is no fraction was asked as one.
    NotAFraction,
    /// A time of another day has no minutes since midnight.
    AnotherDay,
}

impl From<Undefined> for Error {
    fn from(why: Undefined) -> Self {
        Self::Undefined(why)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

impl std::error::Error for Error {}
