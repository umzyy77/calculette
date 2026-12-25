//! The functions and the constants, as ISO 80000-2 writes them: `ln`, `lg`,
//! `lb`, `arcsin`.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

use super::{Parser, half_turn};
use crate::lexer::Token;
use crate::number::whole;
use crate::real::{Function, Real};
use crate::unit::{ANGLE, Unit};
use crate::value::{Kind, Value, is_zero};
use crate::{Error, Undefined};

const PI: [&str; 2] = ["pi", "π"];
const NAMES: [&str; 24] = [
    "sqrt", "cbrt", "exp", "ln", "lg", "lb", "log", "log10", "log2", "abs", "sin", "cos", "tan",
    "arcsin", "arccos", "arctan", "round", "floor", "ceil", "min", "max", "pi", "π", "e",
];
/// The functions that are units too, when no parenthesis follows.
const UNITS_TOO: [&str; 3] = ["min", "max", "lb"];

/// Whether `word` is a function or a constant.
pub(super) fn is_known(word: &str) -> bool {
    NAMES.contains(&word)
}

impl Parser<'_> {
    /// The value of the function or constant `word`, the next piece.
    pub(super) fn function(&mut self, word: &str) -> Result<Option<Value>, Error> {
        if PI.contains(&word) {
            self.advance();
            return Ok(Some(Value::number(Real::pi()?)));
        }
        if word == "e" {
            self.advance();
            return Ok(Some(Value::number(Real::from(1).apply(Function::Exp)?)));
        }
        let calls = self.rest.get(1) == Some(&Token::Sign('('));
        if !is_known(word) || (!calls && UNITS_TOO.contains(&word)) {
            return Ok(None);
        }
        self.advance();
        let values = if self.takes('(') {
            self.arguments()?
        } else {
            vec![self.postfix()?]
        };
        let mut values = values.into_iter();
        let first = values.next().ok_or(Error::Empty)?;
        let rest: Vec<Value> = values.collect();
        call(word, first, rest).map(Some)
    }
}

/// `name` of its values.
fn call(name: &str, first: Value, rest: Vec<Value>) -> Result<Value, Error> {
    match name {
        "min" | "max" => return extreme(name, first, rest),
        "round" => return round(first, &rest),
        _ if !rest.is_empty() => return Err(Error::Unexpected(";".to_owned())),
        _ => {}
    }
    match name {
        "sqrt" => first.root(2, Function::Sqrt),
        "cbrt" => first.root(3, Function::Cbrt),
        "abs" => Ok(if first.amount.value.is_negative() {
            first.negated()
        } else {
            first
        }),
        "floor" => first.rounded(0, BigRational::floor),
        "ceil" => first.rounded(0, BigRational::ceil),
        "sin" | "cos" | "tan" => of_angle(name, &first),
        "arcsin" => to_angle(&first.plain()?, Function::Asin),
        "arccos" => to_angle(&first.plain()?, Function::Acos),
        "arctan" => to_angle(&first.plain()?, Function::Atan),
        "exp" => first.plain()?.apply(Function::Exp).map(Value::number),
        "ln" => first.plain()?.apply(Function::Ln).map(Value::number),
        "lg" | "log10" => logarithm(&first.plain()?, 10),
        // Base 10 on a calculator, e in mathematics.
        "log" => Err(Error::Ambiguous("lg".to_owned(), "ln".to_owned())),
        "lb" | "log2" => logarithm(&first.plain()?, 2),
        _ => Err(Error::Unknown(name.to_owned())),
    }
}

/// The logarithm of `value` in base `base`, whole for `lg(1000)`.
fn logarithm(value: &Real, base: i32) -> Result<Value, Error> {
    let found = value
        .apply(Function::Ln)?
        .over(&Real::from(base).apply(Function::Ln)?)?;
    let near = found.value.round();
    let whole = near
        .numer()
        .to_i32()
        .filter(|power| power.abs() < 5_000)
        .unwrap_or_default();
    let raised = Real::from(base).power(&Real::from(whole))?;
    Ok(Value::number(if raised == *value {
        near.into()
    } else {
        found
    }))
}

/// The smallest or the largest of the values.
fn extreme(name: &str, first: Value, rest: Vec<Value>) -> Result<Value, Error> {
    if rest.is_empty() {
        return Err(Error::Arguments(name.to_owned(), "max(1; 2.5)"));
    }
    rest.into_iter().try_fold(first, |best, next| {
        let other = next.clone().into_unit(&best.unit)?;
        let order = other.amount.compared(&best.amount)?;
        Ok(if (name == "max") == order.is_gt() && order.is_ne() {
            next
        } else {
            best
        })
    })
}

/// `round(2.345; 2)`.
fn round(first: Value, rest: &[Value]) -> Result<Value, Error> {
    match rest {
        [] => round_to(first, &0.into()),
        [digits] => round_to(first, &digits.plain()?),
        _ => Err(Error::Arguments("round".to_owned(), "round(2.345; 2)")),
    }
}

/// `value` with `digits` decimals, half away from zero.
pub(super) fn round_to(value: Value, digits: &Real) -> Result<Value, Error> {
    let digits = digits
        .whole()
        .and_then(ToPrimitive::to_usize)
        .filter(|digits| *digits <= 100)
        .ok_or(Error::TooLarge)?;
    value.rounded(digits, BigRational::round)
}

/// The sine, cosine or tangent of an angle, exact when it can be.
fn of_angle(name: &str, value: &Value) -> Result<Value, Error> {
    let degrees = if value.unit.measures(ANGLE) {
        let degree = Unit::named("°");
        value.clone().into_unit(&degree)?.amount
    } else if value.unit.is_none()
        && value.kind == Kind::Plain
        && (is_zero(&value.amount) || !value.amount.is_exact())
    {
        // `sin(pi / 6)`: pi is only written for radians.
        value.amount.times(&half_turn())?.over(&Real::pi()?)?
    } else {
        return Err(Error::Angle);
    };
    // `sin(pi)` is 0, as far as pi is known: an angle this near a multiple
    // of 15° is taken for that one, and what is not known of it is kept.
    let step = whole(15);
    let near = (&degrees.value / &step).round() * &step;
    let settled = (&degrees.value - &near).abs() <= degrees.error;
    let turn = whole(360);
    let at = if settled { near } else { degrees.value.clone() };
    let within = &at - (&at / &turn).floor() * &turn;
    if settled && let Some(value) = known(name, &within)? {
        // Near these angles, none moves by more than its angle in degrees.
        return Ok(Value::number(Real {
            value,
            error: degrees.error,
        }));
    }
    let radians = Real {
        value: within,
        error: degrees.error,
    }
    .times(&Real::pi()?)?
    .over(&half_turn())?;
    let function = match name {
        "sin" => Function::Sin,
        "cos" => Function::Cos,
        _ => Function::Tan,
    };
    radians.apply(function).map(Value::number)
}

/// The value of `name` at a multiple of 15°, when it is a fraction.
fn known(name: &str, degrees: &BigRational) -> Result<Option<BigRational>, Error> {
    let degrees = degrees.to_integer().to_i32().unwrap_or_default();
    let half = BigRational::new(BigInt::one(), 2.into());
    let sine = |degrees: i32| match degrees.rem_euclid(360) {
        0 | 180 => Some(BigRational::zero()),
        30 | 150 => Some(half.clone()),
        90 => Some(BigRational::one()),
        210 | 330 => Some(-half.clone()),
        270 => Some(-BigRational::one()),
        _ => None,
    };
    Ok(match name {
        "sin" => sine(degrees),
        "cos" => sine(degrees + 90),
        _ => match degrees.rem_euclid(180) {
            0 => Some(BigRational::zero()),
            45 => Some(BigRational::one()),
            90 => return Err(Undefined::TangentOfRightAngle.into()),
            135 => Some(-BigRational::one()),
            _ => None,
        },
    })
}

/// The angle whose sine, cosine or tangent is `value`, in degrees.
///
/// By Niven's theorem, no other fraction than those of [`known`] has an angle
/// that is a fraction of a degree.
fn to_angle(value: &Real, function: Function) -> Result<Value, Error> {
    let (name, first) = match function {
        Function::Asin => ("sin", -90),
        Function::Acos => ("cos", 0),
        _ => ("tan", -75),
    };
    let exact = (first..=first + 180)
        .step_by(15)
        .map(whole)
        .find(|degrees| {
            value.is_exact()
                && known(name, degrees).is_ok_and(|it| it.as_ref() == Some(&value.value))
        });
    let found = match exact {
        Some(degrees) => degrees.into(),
        None => value
            .apply(function)?
            .times(&half_turn())?
            .over(&Real::pi()?)?,
    };
    let degree = Unit::named("°");
    Ok(Value::new(found, degree, Kind::Arc))
}
