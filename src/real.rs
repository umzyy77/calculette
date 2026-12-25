//! A value and how far it may be from the true one: zero for a fraction,
//! hardly more for a root or a sine.

use std::cell::RefCell;
use std::cmp::Ordering;

use astro_float_num::{BigFloat, Consts, Radix, RoundingMode};
use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero, pow};

use crate::Error;
use crate::number::{shifted, ten, whole};

/// Bits of the computed roots, sines and logarithms: some 115 digits.
const PRECISION: usize = 384;
/// The digits counted as certain in what is computed.
const CERTAIN: usize = 100;
/// The digits counted as certain in the value it is computed from.
const READ: usize = 110;
/// Bits of a number at most, some 6 000 digits: a product of forty of them
/// takes no time.
const BITS_MAX: u64 = 20_000;
/// The largest power of ten computed.
const TENS_MAX: i32 = 2_000;

/// A value known to within `error`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Real {
    pub(crate) value: BigRational,
    pub(crate) error: BigRational,
}

/// What `astro-float` computes for this crate.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Function {
    Sqrt,
    Cbrt,
    Exp,
    Ln,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
}

impl From<BigRational> for Real {
    fn from(value: BigRational) -> Self {
        Self {
            value,
            error: BigRational::zero(),
        }
    }
}

impl From<i32> for Real {
    fn from(value: i32) -> Self {
        whole(value).into()
    }
}

impl Real {
    pub(crate) fn is_exact(&self) -> bool {
        self.error.is_zero()
    }

    /// Whether it may be zero.
    pub(crate) fn may_be_zero(&self) -> bool {
        self.value.abs() <= self.error
    }

    /// Itself, computed from a constant that is itself rounded.
    pub(crate) fn read(mut self) -> Self {
        self.error += parts(&self.value, READ);
        self
    }

    /// Fails for zero, and for what may be zero or not.
    fn divides(&self) -> Result<(), Error> {
        if self.is_exact() && self.value.is_zero() {
            return Err(Error::NoResult("a division by zero"));
        }
        (!self.may_be_zero()).ok_or(Error::Imprecise)
    }

    /// Its whole value, when it is one.
    pub(crate) fn whole(&self) -> Option<&BigInt> {
        (self.is_exact() && self.value.is_integer()).then(|| self.value.numer())
    }

    pub(crate) fn negated(&self) -> Self {
        Self {
            value: -&self.value,
            error: self.error.clone(),
        }
    }

    pub(crate) fn plus(&self, other: &Self) -> Result<Self, Error> {
        Self {
            value: &self.value + &other.value,
            error: &self.error + &other.error,
        }
        .bounded()
    }

    pub(crate) fn times(&self, other: &Self) -> Result<Self, Error> {
        let error = self.value.abs() * &other.error
            + other.value.abs() * &self.error
            + &self.error * &other.error;
        Self {
            value: &self.value * &other.value,
            error,
        }
        .bounded()
    }

    /// `self` times `factor`, a fraction such as the size of a unit.
    pub(crate) fn scaled(&self, factor: &BigRational) -> Result<Self, Error> {
        self.times(&factor.clone().into())
    }

    pub(crate) fn over(&self, other: &Self) -> Result<Self, Error> {
        other.divides()?;
        let value = &self.value / &other.value;
        let error = (&self.error + value.abs() * &other.error) / (other.value.abs() - &other.error);
        Self { value, error }.bounded()
    }

    /// `self` to the power of `other`.
    pub(crate) fn power(&self, other: &Self) -> Result<Self, Error> {
        if let Some(size) = other.whole() {
            if size.is_negative() {
                self.divides()?;
            }
            if self.value.is_zero() && self.is_exact() || self.value.is_one() && self.is_exact() {
                return Ok(if size.is_zero() {
                    1.into()
                } else {
                    self.clone()
                });
            }
            let count = size.abs().to_usize().ok_or(Error::TooLarge)?;
            let bits = self.value.numer().bits() + self.value.denom().bits();
            if self.is_exact() && bits.saturating_mul(count as u64) <= BITS_MAX {
                let raised = pow(self.value.clone(), count);
                return Ok(if size.is_negative() {
                    raised.recip()
                } else {
                    raised
                }
                .into());
            }
        } else if self.value.is_negative() && !self.may_be_zero() {
            return Err(Error::NoResult("a power of a negative number"));
        } else if other.is_exact() && *other.value.denom() == BigInt::from(2) {
            // `4^0.5` is 2, and nothing near it.
            return self
                .apply(Function::Sqrt)?
                .power(&BigRational::from(other.value.numer().clone()).into());
        }
        if self.may_be_zero() {
            return if self.is_exact() && other.value.is_positive() {
                Ok(0.into())
            } else {
                Err(Error::Imprecise)
            };
        }
        let positive = Self {
            value: self.value.abs(),
            error: self.error.clone(),
        };
        let result = positive
            .apply(Function::Ln)?
            .times(other)?
            .apply(Function::Exp)?;
        let odd = other.whole().is_some_and(Integer::is_odd);
        Ok(if self.value.is_negative() && odd {
            result.negated()
        } else {
            result
        })
    }

    /// The product of the whole numbers up to it.
    pub(crate) fn factorial(&self) -> Result<Self, Error> {
        let size = self.whole().filter(|size| !size.is_negative());
        let size = size.ok_or(Error::NoResult("a factorial is of a whole number"))?;
        let size = size
            .to_u32()
            .filter(|size| *size <= 1_000)
            .ok_or(Error::TooLarge)?;
        Ok(BigRational::from((2..=size).map(BigInt::from).product::<BigInt>()).into())
    }

    /// Itself rounded by `round`, when what is not known changes nothing.
    pub(crate) fn rounded(&self, round: fn(&BigRational) -> BigRational) -> Result<Self, Error> {
        let low = round(&(&self.value - &self.error));
        if low == round(&(&self.value + &self.error)) {
            Ok(low.into())
        } else {
            Err(Error::Imprecise)
        }
    }

    /// How it compares with `other`, when what is not known changes nothing.
    pub(crate) fn compared(&self, other: &Self) -> Result<Ordering, Error> {
        let apart = &self.value - &other.value;
        let error = &self.error + &other.error;
        if apart.abs() <= error && !error.is_zero() {
            return Err(Error::Imprecise);
        }
        Ok(apart.cmp(&BigRational::zero()))
    }

    /// Pi.
    pub(crate) fn pi() -> Result<Self, Error> {
        Self::from(1).apply(Function::Atan)?.times(&4.into())
    }

    /// `function` of itself.
    pub(crate) fn apply(&self, function: Function) -> Result<Self, Error> {
        if let Some(exact) = self.root(function) {
            return Ok(exact.into());
        }
        // Nothing says on which side of zero it is.
        if matches!(function, Function::Sqrt | Function::Ln) && !self.is_exact() {
            self.divides()?;
        }
        let positive = self.value.is_positive();
        let one = BigRational::one();
        match function {
            Function::Sqrt if !positive => {
                return Err(Error::NoResult("the square root of a negative number"));
            }
            Function::Ln if !positive => {
                return Err(Error::NoResult("a logarithm is of a positive number"));
            }
            Function::Asin | Function::Acos if self.value.abs() - &self.error > one => {
                return Err(Error::NoResult("a sine is between -1 and 1"));
            }
            _ => {}
        }
        if matches!(function, Function::Tan) {
            // Its two sides of 90° are far apart: a division sees it.
            return self.apply(Function::Sin)?.over(&self.apply(Function::Cos)?);
        }
        // A sine known to be 1 or hardly less is not taken past 1.
        let inside = |at: BigRational| match function {
            Function::Asin | Function::Acos => at.clamp(-one.clone(), one.clone()),
            _ => at,
        };
        let value = compute(&inside(self.value.clone()), function, PRECISION)?;
        // The value itself is read to so many digits: `ln(1 + 10^-150)` is
        // not the logarithm of 1.
        let read = &self.error + parts(&self.value, READ);
        // Of these functions, a sine and a cosine alone go up and down: they
        // never move faster than their angle.
        let moved = if matches!(function, Function::Sin | Function::Cos) {
            read
        } else {
            let end = |at: BigRational| {
                compute(&inside(at), function, PRECISION).map(|end| (end - &value).abs())
            };
            end(&self.value - &read)?.max(end(&self.value + &read)?)
        };
        // Three values are computed at most, each as certain as the others.
        let own = parts(&value, CERTAIN) * whole(3);
        Self {
            value,
            error: own + moved,
        }
        .bounded()
    }

    /// The root of a square or of a cube, `exp(0)` and `ln(1)`.
    fn root(&self, function: Function) -> Option<BigRational> {
        if !self.is_exact() {
            return None;
        }
        let of = |root: fn(&BigInt) -> BigInt, size: usize| {
            let found = BigRational::new(root(self.value.numer()), root(self.value.denom()));
            (pow(found.clone(), size) == self.value).then_some(found)
        };
        match function {
            Function::Sqrt if !self.value.is_negative() => of(BigInt::sqrt, 2),
            Function::Cbrt => of(BigInt::cbrt, 3),
            Function::Exp if self.value.is_zero() => Some(BigRational::one()),
            Function::Ln if self.value.is_one() => Some(BigRational::zero()),
            _ => None,
        }
    }

    /// Fails for a number so long that the next steps would take minutes.
    fn bounded(self) -> Result<Self, Error> {
        let bits = |value: &BigRational| value.numer().bits() + value.denom().bits();
        (bits(&self.value) + bits(&self.error) <= 4 * BITS_MAX).ok_or(Error::TooLarge)?;
        Ok(self)
    }
}

thread_local! {
    /// Pi and the others, computed once: a logarithm would take 15 ms.
    static CONSTANTS: RefCell<Option<Consts>> = const { RefCell::new(None) };
}

/// How much of `value` its first `digits` digits leave out.
fn parts(value: &BigRational, digits: usize) -> BigRational {
    value.abs() / ten(digits)
}

/// `function` of `value`, on `precision` bits, by `astro-float`.
fn compute(
    value: &BigRational,
    function: Function,
    precision: usize,
) -> Result<BigRational, Error> {
    CONSTANTS.with_borrow_mut(|kept| {
        let constants = match kept {
            Some(constants) => constants,
            None => kept.insert(Consts::new().map_err(|_memory| Error::TooLarge)?),
        };
        compute_with(constants, value, function, precision)
    })
}

fn compute_with(
    constants: &mut Consts,
    value: &BigRational,
    function: Function,
    precision: usize,
) -> Result<BigRational, Error> {
    let near = RoundingMode::ToEven;
    let mut read = |whole: &BigInt| {
        BigFloat::parse(&whole.to_string(), Radix::Dec, precision, near, constants)
    };
    let (over, under) = (read(value.numer()), read(value.denom()));
    let at = over.div(&under, precision, near);
    let c = constants;
    let found = match function {
        Function::Sqrt => at.sqrt(precision, near),
        Function::Cbrt => at.cbrt(precision, near),
        Function::Exp => at.exp(precision, near, c),
        Function::Ln => at.ln(precision, near, c),
        Function::Sin => at.sin(precision, near, c),
        Function::Cos => at.cos(precision, near, c),
        Function::Tan => at.tan(precision, near, c),
        Function::Asin => at.asin(precision, near, c),
        Function::Acos => at.acos(precision, near, c),
        Function::Atan => at.atan(precision, near, c),
    };
    if found.is_nan() || found.is_inf() {
        return Err(if matches!(function, Function::Exp) {
            Error::TooLarge
        } else {
            Error::Imprecise
        });
    }
    let (sign, digits, exponent) = found
        .convert_to_radix(Radix::Dec, near, c)
        .map_err(|_memory| Error::TooLarge)?;
    (exponent.abs() <= TENS_MAX).ok_or(Error::TooLarge)?;
    let whole = BigInt::from_radix_be(num_bigint::Sign::Plus, &digits, 10).unwrap_or_default();
    let size = i32::try_from(digits.len()).unwrap_or(i32::MAX);
    let shift = isize::try_from(exponent.saturating_sub(size)).map_err(|_size| Error::TooLarge)?;
    let value = shifted(&whole.into(), shift);
    Ok(if sign.is_negative() { -value } else { value })
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "tests")]
mod tests {
    use super::*;

    const ALL: [Function; 10] = [
        Function::Sqrt,
        Function::Cbrt,
        Function::Exp,
        Function::Ln,
        Function::Sin,
        Function::Cos,
        Function::Tan,
        Function::Asin,
        Function::Acos,
        Function::Atan,
    ];

    /// Values around `near`, from far to nearer than what is computed.
    fn around(near: &BigRational) -> impl Iterator<Item = BigRational> {
        [1, 7, 40, 90, 105, 112, 118, 150, 200]
            .into_iter()
            .flat_map(move |size| {
                let step = BigRational::new(3.into(), pow(BigInt::from(10), size));
                [near + &step, near - &step]
            })
    }

    /// The error said is never less than the true one, known from three
    /// times as many bits.
    #[test]
    fn the_error_said_covers_the_true_one() {
        let quarter = compute(&BigRational::one(), Function::Atan, 1_200).unwrap();
        let two = BigRational::from(BigInt::from(2));
        let places = [
            BigRational::zero(),
            BigRational::one(),
            -BigRational::one(),
            &quarter * &two,
            &quarter * &two * &two,
            BigRational::new(7.into(), 3.into()),
            BigRational::from(BigInt::from(1_000_000)),
            BigRational::from(pow(BigInt::from(10), 60)),
        ];
        let mut checked = 0;
        for value in places.iter().flat_map(around) {
            for function in ALL {
                let Ok(wanted) = compute(&value, function, 1_200) else {
                    continue;
                };
                let found = match Real::from(value.clone()).apply(function) {
                    Ok(found) => found,
                    Err(error) => {
                        // Too near 90° to tell its side.
                        let tangent = matches!(function, Function::Tan);
                        assert!(tangent, "{function:?} {value}: {error}");
                        continue;
                    }
                };
                let apart = (&found.value - &wanted).abs();
                // What the 1 200 bits themselves leave out.
                assert!(
                    apart <= &found.error + parts(&wanted, 300),
                    "{function:?} {value}"
                );
                checked += 1;
            }
        }
        assert!(checked > 700, "{checked}");
    }
}
