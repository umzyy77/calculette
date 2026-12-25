//! The units, and what they measure.

mod table;

use num_rational::BigRational;
use num_traits::{One, Zero, pow};

pub(crate) use self::table::{find, two_ways};
use crate::Error;

/// What can be measured, one place each. Money has one place per currency:
/// none changes into another here.
pub(crate) const KINDS: usize = 16;
/// The place of the angles, in degrees.
pub(crate) const ANGLE: usize = 8;
/// The place of the time, in seconds.
pub(crate) const TIME: usize = 2;
/// The place of the temperature, in kelvins.
const HEAT: usize = 3;
/// The first place of the money.
const MONEY: usize = 9;

/// How many times each kind is measured: a speed is a length, and a time -1.
pub(crate) type Dimension = [i32; KINDS];

/// One unit, such as the kilometre.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Base {
    pub(crate) symbol: String,
    /// Its size, in the units of the international system.
    pub(crate) scale: BigRational,
    /// The kelvins at its zero.
    pub(crate) zero: BigRational,
    pub(crate) dimension: Dimension,
}

/// Units multiplied together, such as km/h.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Unit(Vec<(Base, i32)>);

impl From<Base> for Unit {
    fn from(base: Base) -> Self {
        Self(vec![(base, 1)])
    }
}

impl Unit {
    /// Whether it is a number alone.
    pub(crate) fn is_none(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn dimension(&self) -> Dimension {
        let mut sum = [0; KINDS];
        for (base, power) in &self.0 {
            for (total, one) in sum.iter_mut().zip(base.dimension) {
                *total += one * power;
            }
        }
        sum
    }

    pub(crate) fn scale(&self) -> BigRational {
        self.0
            .iter()
            .fold(BigRational::one(), |scale, (base, power)| {
                scale * raised(&base.scale, *power)
            })
    }

    /// Whether it measures only `kind`, once.
    pub(crate) fn measures(&self, kind: usize) -> bool {
        self.dimension()
            .iter()
            .enumerate()
            .all(|(at, power)| *power == i32::from(at == kind))
    }

    /// Whether it counts from another zero than the absolute one: twice 20 °C
    /// is not 40 °C.
    pub(crate) fn has_own_zero(&self) -> bool {
        self.thermometer().is_some_and(|base| !base.zero.is_zero())
    }

    /// The degrees of a thermometer, whose zero is not nothing.
    pub(crate) fn thermometer(&self) -> Option<&Base> {
        match self.0.as_slice() {
            [(base, 1)] if self.measures(HEAT) => Some(base),
            _ => None,
        }
    }

    /// `self` times `other` to the `sign`, with what to multiply the amount
    /// by: the minutes of km/h * min become hours.
    pub(crate) fn times(&self, other: &Self, sign: i32) -> (Self, BigRational) {
        let mut product = self.0.clone();
        let mut factor = BigRational::one();
        for (base, power) in &other.0 {
            let power = power * sign;
            match product
                .iter_mut()
                .find(|(known, _)| known.dimension == base.dimension)
            {
                Some((known, total)) => {
                    factor *= raised(&(&base.scale / &known.scale), power);
                    *total += power;
                }
                None => product.push((base.clone(), power)),
            }
        }
        product.retain(|(_, power)| *power != 0);
        (Self(product), factor)
    }

    /// Itself to the `over`/`under`, when its powers stay whole.
    pub(crate) fn power(&self, over: i32, under: i32) -> Option<Self> {
        self.0
            .iter()
            .map(|(base, power)| {
                let total = power.checked_mul(over)?;
                (total % under == 0).then(|| (base.clone(), total / under))
            })
            .collect::<Option<Vec<_>>>()
            .map(|mut powers| {
                powers.retain(|(_, power)| *power != 0);
                Self(powers)
            })
    }

    /// Fails when `self` and `other` do not measure the same thing.
    pub(crate) fn same_kind(&self, other: &Self) -> Result<(), Error> {
        let (one, two) = (self.dimension(), other.dimension());
        if one == two {
            return Ok(());
        }
        let money = |dimension: Dimension| dimension.iter().skip(MONEY).any(|power| *power != 0);
        if money(one) && money(two) {
            return Err(Error::ExchangeRate);
        }
        Err(Error::Units(self.name(), other.name()))
    }

    /// The unit of this symbol.
    pub(crate) fn named(symbol: &str) -> Self {
        find(symbol).map_or_default(Self::from)
    }

    /// Whether it is a currency alone.
    pub(crate) fn is_money(&self) -> bool {
        (MONEY..KINDS).any(|kind| self.measures(kind))
    }

    /// Whether its size is only known with many digits, as the radian's.
    pub(crate) fn is_rounded(&self) -> bool {
        self.0.iter().any(|(base, _)| base.symbol == "rad")
    }

    /// Itself, or the unit of the international system when several units
    /// measure one simple thing: `mph·h` is a length. With what to multiply
    /// the amount by.
    pub(crate) fn simplified(self) -> (Self, BigRational) {
        let simple = [
            (None, None),
            (Some(0), Some("m")),
            (Some(1), Some("kg")),
            (Some(TIME), Some("s")),
        ];
        for (kind, symbol) in simple {
            let same = match kind {
                Some(kind) => self.measures(kind),
                None => self.dimension() == [0; KINDS],
            };
            if self.0.len() > 1 && same {
                let unit = symbol.and_then(find).map_or_default(Self::from);
                let factor = self.scale() / unit.scale();
                return (unit, factor);
            }
        }
        (self, BigRational::one())
    }

    /// Its name, or « a number » for none.
    fn name(&self) -> String {
        if self.is_none() {
            "a number".to_owned()
        } else {
            self.to_string()
        }
    }
}

impl std::fmt::Display for Unit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut first = true;
        let above = self.0.iter().filter(|(_, power)| *power > 0);
        let below = self.0.iter().filter(|(_, power)| *power < 0);
        for (base, power) in above.chain(below) {
            match (first, *power > 0) {
                (true, true) => {}
                (true, false) => f.write_str("1/")?,
                (false, true) => f.write_str("·")?,
                (false, false) => f.write_str("/")?,
            }
            first = false;
            f.write_str(&base.symbol)?;
            if power.abs() > 1 {
                write!(f, "^{}", power.abs())?;
            }
        }
        Ok(())
    }
}

/// `value` to the `power`. None of the units is zero.
fn raised(value: &BigRational, power: i32) -> BigRational {
    let size = usize::try_from(power.unsigned_abs()).unwrap_or_default();
    let raised = pow(value.clone(), size);
    if power < 0 && !raised.is_zero() {
        raised.recip()
    } else {
        raised
    }
}
