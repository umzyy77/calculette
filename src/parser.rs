//! Reads a calculation and works it out: `+ -`, then `* /`, then `^`, then
//! `! %`, a unit going with the number before it.

mod function;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, ToPrimitive, Zero};

use crate::lexer::Token;
use crate::number::whole;
use crate::real::Real;
use crate::unit::{self, ANGLE, Unit};
use crate::value::{Kind, Value};
use crate::{Answer, Error};

/// Parentheses and signs inside one another at most.
const DEPTH_MAX: usize = 16;
/// The words before what a result is wanted in.
const INTO: [&str; 7] = ["to", "in", "en", "into", "as", "vers", "dans"];
/// The words after how many decimals to keep.
const DECIMALS: [&str; 6] = [
    "dp",
    "decimal",
    "decimals",
    "décimale",
    "décimales",
    "decimales",
];
/// The words that multiply the number before them. A billion is another
/// number in French.
const MULTIPLES: [(&str, u32); 6] = [
    ("mille", 1_000),
    ("thousand", 1_000),
    ("million", 1_000_000),
    ("millions", 1_000_000),
    ("milliard", 1_000_000_000),
    ("milliards", 1_000_000_000),
];
/// The words between a percentage and what it is of.
const OF: [&str; 5] = ["of", "de", "du", "des", "sur"];

/// The place reached in the pieces of a calculation.
pub(crate) struct Parser<'a> {
    rest: &'a [Token],
    depth: usize,
}

/// Works out `tokens`.
pub(crate) fn answer(tokens: &[Token]) -> Result<Answer, Error> {
    if tokens.is_empty() {
        return Err(Error::Empty);
    }
    let mut parser = Parser {
        rest: tokens,
        depth: 0,
    };
    let mut value = parser.sum()?;
    while parser.starts_conversion() {
        parser.advance();
        if parser.word().as_deref() == Some("fraction") {
            parser.advance();
            return parser
                .rest
                .first()
                .map_or_else(|| value.into_fraction(), |token| Err(unexpected(token)));
        }
        value = parser.converted(value)?;
    }
    match parser.rest.first() {
        None => value.answer(),
        Some(token) => Err(unexpected(token)),
    }
}

/// Why `token` cannot be here.
fn unexpected(token: &Token) -> Error {
    match token {
        Token::Word(word) if unit::find(word).is_none() && !function::is_known(word) => {
            Error::Unknown(word.clone())
        }
        Token::Word(word) => Error::MissingSign(word.clone()),
        Token::Sign('(') => Error::MissingSign("(".to_owned()),
        Token::Sign(sign) => Error::Unexpected(sign.to_string()),
        Token::Number(_) | Token::Clock(_) => Error::Unexpected("number".to_owned()),
    }
}

impl Parser<'_> {
    fn advance(&mut self) {
        self.rest = self.rest.get(1..).unwrap_or_default();
    }

    /// The next piece, when it is `sign`: passed.
    fn takes(&mut self, sign: char) -> bool {
        let found = self.rest.first() == Some(&Token::Sign(sign));
        if found {
            self.advance();
        }
        found
    }

    /// The next word, in lower case.
    fn word(&self) -> Option<String> {
        match self.rest.first() {
            Some(Token::Word(word)) => Some(word.to_lowercase()),
            _ => None,
        }
    }

    fn missing(&self) -> Error {
        self.rest
            .first()
            .map_or_else(|| Error::Unexpected("end".to_owned()), unexpected)
    }

    /// Whether what follows says what the result is wanted in. `in` is also
    /// the inch: `3 in to cm`, `3 in in cm`.
    fn starts_conversion(&self) -> bool {
        let Some(word) = self.word() else {
            return false;
        };
        let into = |token: Option<&Token>| matches!(token, Some(Token::Word(word)) if INTO.contains(&word.to_lowercase().as_str()));
        let next = self.rest.get(1);
        INTO.contains(&word.as_str())
            && (word != "in"
                || matches!(next, Some(Token::Word(_) | Token::Sign('%'))) && !into(next))
    }

    /// `value` in the unit written here.
    fn converted(&mut self, value: Value) -> Result<Value, Error> {
        if self.takes('%') {
            return value.into_percent();
        }
        if let Some(Token::Number(digits)) = self.rest.first() {
            let digits = Real::from(digits.clone());
            self.advance();
            // `to 2 dp`, `en 2 décimales`, `to 2 decimal places`.
            self.word()
                .is_some_and(|word| DECIMALS.contains(&word.as_str()))
                .ok_or_else(|| self.missing())?;
            self.advance();
            if self
                .word()
                .is_some_and(|word| word == "places" || word == "place")
            {
                self.advance();
            }
            return function::round_to(value, &digits);
        }
        let unit = self.unit()?.ok_or_else(|| self.missing())?;
        value.into_unit(&unit)
    }

    /// Counts one more calculation inside another.
    fn deeper(&mut self) -> Result<(), Error> {
        self.depth += 1;
        (self.depth <= DEPTH_MAX).ok_or(Error::TooLarge)
    }

    /// Terms added and taken away.
    fn sum(&mut self) -> Result<Value, Error> {
        self.deeper()?;
        let mut total = self.product()?;
        loop {
            let plus = self.takes('+');
            if !plus && !self.takes('-') {
                self.depth -= 1;
                return Ok(total);
            }
            total = total.plus(self.product()?, plus)?;
        }
    }

    /// Factors multiplied and divided.
    fn product(&mut self) -> Result<Value, Error> {
        let mut total = self.factor()?;
        let mut last_plain = total.unit.is_none();
        let mut divided = false;
        loop {
            let modulo = matches!(self.word().as_deref(), Some("mod" | "modulo"));
            if modulo {
                self.advance();
                total = total.modulo(self.factor()?)?;
                continue;
            }
            let by = self.takes('/');
            if !by && !self.takes('*') && !self.takes('·') {
                return Ok(total);
            }
            let next = self.factor()?;
            // `1/2 cup` is half a cup, `1 / 2 s` is not half a second.
            if by && next.kind == Kind::Written && last_plain && (divided || total.unit.is_none()) {
                let shown = next.unit.to_string();
                return Err(Error::Ambiguous(
                    format!("(… / …) {shown}"),
                    format!("… / (… {shown})"),
                ));
            }
            last_plain = next.unit.is_none();
            divided = by;
            total = if by {
                total.over(&next)?
            } else {
                total.times(&next)?
            };
        }
    }

    /// A factor, with its sign: `-2^2` is -4.
    fn factor(&mut self) -> Result<Value, Error> {
        let mut negative = false;
        loop {
            if self.takes('-') {
                negative = !negative;
            } else if !self.takes('+') {
                break;
            }
        }
        let value = self.power()?;
        // `17 % of 2349`.
        let value = if value.kind == Kind::Percent
            && self.word().is_some_and(|word| OF.contains(&word.as_str()))
        {
            self.advance();
            self.deeper()?;
            let of = self.factor()?;
            self.depth -= 1;
            value.times(&of)?
        } else {
            value
        };
        Ok(if negative { value.negated() } else { value })
    }

    /// `2^10`, `2^3^2` being `2^(3^2)`.
    fn power(&mut self) -> Result<Value, Error> {
        let base = self.postfix()?;
        if !self.takes('^') {
            return Ok(base);
        }
        self.deeper()?;
        let negative = self.takes('-');
        let size = self.power()?;
        self.depth -= 1;
        base.power(&if negative { size.negated() } else { size })
    }

    /// A value and the signs after it, `5!` and `20 %`.
    fn postfix(&mut self) -> Result<Value, Error> {
        let mut value = self.value()?;
        if self.takes('!') {
            // `4!!` is not (4!)!: it is 8 for some, and a mistake for most.
            if self.rest.first() == Some(&Token::Sign('!')) {
                return Err(Error::Unexpected("!".to_owned()));
            }
            value = value.factorial()?;
        }
        if self.takes('%') {
            value = value.percent()?;
        }
        Ok(value)
    }

    fn value(&mut self) -> Result<Value, Error> {
        match self.rest.first() {
            Some(Token::Number(number)) => {
                let mut number = number.clone();
                self.advance();
                // `2 millions`.
                if let Some(word) = self.word()
                    && let Some((_, size)) = MULTIPLES.iter().find(|(name, _)| *name == word)
                {
                    self.advance();
                    number *= BigInt::from(*size);
                }
                self.quantity(number)
            }
            Some(Token::Clock(hours)) => {
                let clock = Value::clock(hours.clone())?;
                self.advance();
                Ok(clock)
            }
            Some(Token::Sign('(')) => {
                self.advance();
                let mut value = self.sum()?;
                if !self.takes(')') {
                    return Err(self.rest.first().map_or_else(
                        || Error::Unexpected("end, ) is missing".to_owned()),
                        unexpected,
                    ));
                }
                if value.kind == Kind::Written {
                    value.kind = Kind::Plain;
                }
                // `(3 + 4) km`.
                if value.unit.is_none()
                    && value.kind == Kind::Plain
                    && let Some(unit) = self.unit_after()?
                {
                    value.unit = unit;
                }
                Ok(value)
            }
            Some(Token::Word(word)) => {
                let word = word.clone();
                if let Some(value) = self.function(&word)? {
                    return Ok(value);
                }
                let unit = self.unit()?.ok_or(Error::Unknown(word))?;
                // `$5`.
                if unit.is_money()
                    && let Some(Token::Number(number)) = self.rest.first()
                {
                    let number = number.clone();
                    self.advance();
                    return Ok(Value::new(number.into(), unit, Kind::Written));
                }
                Ok(Value::new(1.into(), unit, Kind::Plain))
            }
            _ => Err(self.missing()),
        }
    }

    /// `number` and its unit, the smaller ones after it included: `3 h 45 min`.
    fn quantity(&mut self, number: BigRational) -> Result<Value, Error> {
        let Some(first) = self.unit_after()? else {
            return Ok(Value::number(number.into()));
        };
        let mut total = number;
        let mut last = first.clone();
        while let Some(Token::Number(more)) = self.rest.first() {
            let more = more.clone();
            self.advance();
            let next = match self.unit_after()? {
                Some(unit) => unit,
                // `3h45`.
                None if last.to_string() == "h" && more < whole(60) => Unit::named("min"),
                None => return Err(Error::Unexpected("number".to_owned())),
            };
            let smaller = next.scale() < last.scale();
            if next.dimension() != last.dimension() || !smaller || next.thermometer().is_some() {
                return Err(Error::Unexpected(next.to_string()));
            }
            total += more * next.scale() / first.scale();
            last = next;
        }
        Ok(Value::new(total.into(), first, Kind::Written))
    }

    /// The unit of the number before, not the one a result is wanted in.
    fn unit_after(&mut self) -> Result<Option<Unit>, Error> {
        if self.starts_conversion() {
            return Ok(None);
        }
        self.unit()
    }

    /// The units written here, `km/h`, `m/s^2` or `N·m`. Two side by side are
    /// no product: `3 livres sterling`.
    fn unit(&mut self) -> Result<Option<Unit>, Error> {
        let Some(mut unit) = self.one_unit()? else {
            return Ok(None);
        };
        loop {
            let before = self.rest;
            let sign = if self.takes('/') {
                -1
            } else if self.takes('·') {
                1
            } else {
                return Ok(Some(unit));
            };
            let Some(next) = self.one_unit()? else {
                self.rest = before;
                return Ok(Some(unit));
            };
            let (product, factor) = unit.times(&next, sign);
            // `km/m` is a number, not a unit.
            if !factor.is_one() {
                return Err(Error::Unexpected(next.to_string()));
            }
            unit = product;
        }
    }

    /// One unit and its power; nothing passed when there is none here.
    fn one_unit(&mut self) -> Result<Option<Unit>, Error> {
        let Some(Token::Word(word)) = self.rest.first() else {
            return Ok(None);
        };
        if let Some((one, other)) = unit::two_ways(word) {
            return Err(Error::Ambiguous(one.to_owned(), other.to_owned()));
        }
        // `US cup`, as it is shown.
        if word == "US"
            && let Some(Token::Word(next)) = self.rest.get(1)
            && unit::find(next).is_some_and(|base| Unit::from(base).to_string().starts_with("US "))
        {
            self.advance();
            return self.one_unit();
        }
        let calls = self.rest.get(1) == Some(&Token::Sign('('));
        let Some(base) = unit::find(word).filter(|_| !(calls && function::is_known(word))) else {
            return Ok(None);
        };
        self.advance();
        let mut unit = Unit::from(base);
        // « 20 degrees Celsius ».
        if unit.measures(ANGLE)
            && let Some(Token::Word(word)) = self.rest.first()
            && let Some(heat) = unit::find(word)
                .map(Unit::from)
                .filter(|unit| unit.thermometer().is_some())
        {
            self.advance();
            unit = heat;
        }
        let (sign, size, rest) = match self.rest {
            [Token::Sign('^'), Token::Number(size), rest @ ..] => (1, size, rest),
            [
                Token::Sign('^'),
                Token::Sign('-'),
                Token::Number(size),
                rest @ ..,
            ] => (-1, size, rest),
            _ => return Ok(Some(unit)),
        };
        let power = size
            .to_i32()
            .filter(|power| size.is_integer() && (1..=99).contains(power))
            .ok_or(Error::TooLarge)?;
        self.rest = rest;
        Ok(unit.power(power * sign, 1))
    }

    /// The values between the parentheses of a function.
    fn arguments(&mut self) -> Result<Vec<Value>, Error> {
        let mut values = vec![self.sum()?];
        while self.takes(';') {
            values.push(self.sum()?);
        }
        self.takes(')').ok_or_else(|| self.missing())?;
        Ok(values)
    }
}

/// Half a turn, in degrees.
fn half_turn() -> Real {
    180.into()
}

/// Whether `value` is zero, for sure.
fn is_zero(value: &Real) -> bool {
    value.is_exact() && value.value.is_zero()
}
