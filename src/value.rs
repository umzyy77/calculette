//! A value with its unit, and what may be done with it.

use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive};

use crate::number::{ten, whole};
use crate::real::{Function, Real};
use crate::unit::{TIME, Unit};
use crate::{Answer, Error, answer};

/// What a value came from, when it changes what may be done with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A number, or a quantity worked out.
    Plain,
    /// A quantity as it is written, `5 kg`.
    Written,
    /// `20 %`.
    Percent,
    /// A time of day, in hours.
    Clock,
    /// The time between two times of day.
    Lapse,
    /// What asin, acos and atan give.
    Arc,
    /// Temperatures added or taken away: a reading or a difference.
    Heat,
}

/// A number and its unit.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Value {
    pub(crate) amount: Real,
    pub(crate) unit: Unit,
    pub(crate) kind: Kind,
}

impl Value {
    pub(crate) fn new(amount: Real, unit: Unit, kind: Kind) -> Self {
        Self { amount, unit, kind }
    }

    pub(crate) fn number(amount: Real) -> Self {
        Self::new(amount, Unit::default(), Kind::Plain)
    }

    /// `8:40`.
    pub(crate) fn clock(hours: BigRational) -> Result<Self, Error> {
        if hours >= whole(24) {
            return Err(Error::Ambiguous(
                "24 h 30 min".to_owned(),
                "0:30".to_owned(),
            ));
        }
        Ok(Self::new(hours.into(), hour(), Kind::Clock))
    }

    /// Its number, when it has no unit.
    pub(crate) fn plain(&self) -> Result<Real, Error> {
        self.unit.same_kind(&Unit::default())?;
        self.amount.scaled(&self.unit.scale())
    }

    pub(crate) fn negated(mut self) -> Self {
        self.amount = self.amount.negated();
        self
    }

    pub(crate) fn percent(mut self) -> Result<Self, Error> {
        self.unit
            .is_none()
            .ok_or_else(|| Error::Unexpected("%".to_owned()))?;
        self.amount = self.amount.over(&100.into())?;
        self.kind = Kind::Percent;
        Ok(self)
    }

    pub(crate) fn factorial(mut self) -> Result<Self, Error> {
        self.amount = self.plain()?.factorial()?;
        Ok(self)
    }

    /// Itself rounded by `round` with `digits` decimals, as it is shown: 12.5 %
    /// is no 0.125 there.
    pub(crate) fn rounded(
        mut self,
        digits: usize,
        round: fn(&BigRational) -> BigRational,
    ) -> Result<Self, Error> {
        if self.kind == Kind::Clock {
            return Err(Error::Unexpected("time of day".to_owned()));
        }
        let digits = digits + if self.kind == Kind::Percent { 2 } else { 0 };
        let ten = ten(digits);
        let whole = self.amount.scaled(&ten)?.rounded(round)?;
        self.amount = whole.scaled(&ten.recip())?;
        Ok(self)
    }

    /// Fails for what is a place, not a quantity: twice 8:40 or twice 20 °C
    /// is nothing.
    fn counted(&self) -> Result<(), Error> {
        if self.kind == Kind::Clock {
            return Err(Error::Ambiguous(
                "3 h 45 min".to_owned(),
                "3 min 45 s".to_owned(),
            ));
        }
        if self.unit.has_own_zero() {
            return Err(Error::Temperature);
        }
        Ok(())
    }

    /// Itself in `unit`, a thermometer's zero counted.
    pub(crate) fn into_unit(self, unit: &Unit) -> Result<Self, Error> {
        self.unit.same_kind(unit)?;
        if self.unit == *unit {
            return Ok(self);
        }
        let mut amount = self.amount.scaled(&(self.unit.scale() / unit.scale()))?;
        if self.unit.is_rounded() || unit.is_rounded() {
            amount = amount.read();
        }
        if let (Some(from), Some(to)) = (self.unit.thermometer(), unit.thermometer()) {
            let coldest = -(&from.zero / &from.scale);
            if self.amount.value < coldest {
                return Err(Error::NoResult("it is below the absolute zero"));
            }
            let shift = (&from.zero - &to.zero) / &to.scale;
            if self.kind == Kind::Heat {
                return Err(Error::Temperature);
            }
            amount = amount.plus(&shift.into())?;
        }
        Ok(Self::new(amount, unit.clone(), Kind::Plain))
    }

    /// `self` with `other` added, or taken away.
    pub(crate) fn plus(self, other: Self, adds: bool) -> Result<Self, Error> {
        let other = if adds { other } else { other.negated() };
        // `2349 + 20 %`.
        if other.kind == Kind::Percent && self.kind != Kind::Percent {
            if self.kind == Kind::Clock {
                return Err(Error::Unexpected("%".to_owned()));
            }
            if self.unit.has_own_zero() {
                return Err(Error::Temperature);
            }
            let mut total = self;
            total.amount = total.amount.times(&other.amount.plus(&1.into())?)?;
            total.kind = Kind::Plain;
            return Ok(total);
        }
        if self.kind == Kind::Clock || other.kind == Kind::Clock {
            return self.at_clock(other, adds);
        }
        let hot = self.unit.has_own_zero() || other.unit.has_own_zero();
        if hot && self.unit != other.unit {
            return Err(Error::Temperature);
        }
        let kind = match (self.kind, other.kind) {
            _ if hot => Kind::Heat,
            (Kind::Percent, Kind::Percent) => Kind::Percent,
            (Kind::Percent, _) => return Err(Error::Unexpected("%".to_owned())),
            _ => Kind::Plain,
        };
        self.unit.same_kind(&other.unit)?;
        let other = other.into_unit(&self.unit)?;
        Ok(Self::new(self.amount.plus(&other.amount)?, self.unit, kind))
    }

    /// `11:15 - 8:40`, `14:30 + 2 h`.
    fn at_clock(self, other: Self, adds: bool) -> Result<Self, Error> {
        let kind = match (self.kind, other.kind) {
            (Kind::Clock, Kind::Clock) if !adds => Kind::Lapse,
            (Kind::Clock, Kind::Plain | Kind::Written | Kind::Lapse)
                if other.unit.measures(TIME) =>
            {
                Kind::Clock
            }
            _ => return Err(Error::Unexpected("time of day".to_owned())),
        };
        let hours = self.amount.plus(&other.into_unit(&hour())?.amount)?;
        let day = Real::from(24);
        if hours.value.is_negative() || hours.compared(&day)?.is_ge() {
            return Err(Error::NoResult("it passes midnight"));
        }
        Ok(Self::new(hours, hour(), kind))
    }

    pub(crate) fn times(self, other: &Self) -> Result<Self, Error> {
        self.multiplied(other, 1)
    }

    pub(crate) fn over(self, other: &Self) -> Result<Self, Error> {
        self.multiplied(other, -1)
    }

    fn multiplied(self, other: &Self, sign: i32) -> Result<Self, Error> {
        for (one, two) in [(&self, other), (other, &self)] {
            one.counted()?;
            if one.kind == Kind::Arc && (!two.amount.is_exact() || two.amount == 180.into()) {
                return Err(Error::AlreadyDegrees);
            }
        }
        let (unit, factor) = self.unit.times(&other.unit, sign);
        let (unit, simpler) = unit.simplified();
        let amount = if sign > 0 {
            self.amount.times(&other.amount)?
        } else {
            self.amount.over(&other.amount)?
        };
        let factor = factor * simpler;
        let mut amount = amount.scaled(&factor)?;
        if !factor.is_one() && (self.unit.is_rounded() || other.unit.is_rounded()) {
            amount = amount.read();
        }
        Ok(Self::new(amount, unit, Kind::Plain))
    }

    /// What is left of `self` divided by `other`.
    pub(crate) fn modulo(self, other: Self) -> Result<Self, Error> {
        self.counted()?;
        other.counted()?;
        let other = other.into_unit(&self.unit)?;
        let times = self
            .amount
            .over(&other.amount)?
            .rounded(BigRational::floor)?;
        let left = self.amount.plus(&times.times(&other.amount)?.negated())?;
        Ok(Self::new(left, self.unit, Kind::Plain))
    }

    pub(crate) fn power(self, size: &Self) -> Result<Self, Error> {
        let size = size.plain()?;
        if self.unit.is_none() {
            return Ok(Self::number(self.amount.power(&size)?));
        }
        self.counted()?;
        let over = size.value.numer().to_i32().filter(|_| size.is_exact());
        let unit = over
            .zip(size.value.denom().to_i32())
            .and_then(|(over, under)| self.unit.power(over, under));
        let unit = unit.ok_or(Error::NoResult("a unit to this power"))?;
        Ok(Self::new(self.amount.power(&size)?, unit, Kind::Plain))
    }

    /// The square or cube root, of an area too.
    pub(crate) fn root(self, size: i32, function: Function) -> Result<Self, Error> {
        let unit = self
            .unit
            .power(1, size)
            .ok_or(Error::NoResult("the root of this unit"))?;
        Ok(Self::new(self.amount.apply(function)?, unit, Kind::Plain))
    }

    pub(crate) fn into_percent(self) -> Result<Self, Error> {
        Ok(Self::new(self.plain()?, Unit::default(), Kind::Percent))
    }

    pub(crate) fn into_fraction(self) -> Result<Answer, Error> {
        let amount = self.plain()?;
        amount
            .is_exact()
            .ok_or(Error::NoResult("it is not a fraction"))?;
        Ok(Answer::new(amount.value.to_string(), true))
    }

    /// What is shown of it.
    pub(crate) fn answer(self) -> Result<Answer, Error> {
        match self.kind {
            Kind::Clock | Kind::Lapse => return self.clock_answer(),
            Kind::Percent => {
                let shown = answer::digits(&self.amount.scaled(&whole(100))?)?;
                return Ok(shown.followed_by(" %"));
            }
            _ => {}
        }
        let shown = answer::digits(&self.amount)?;
        if self.unit.is_none() {
            return Ok(shown);
        }
        let unit = self.unit.to_string();
        Ok(shown.followed_by(&if unit == "°" {
            unit
        } else {
            format!(" {unit}")
        }))
    }

    /// `16:30`, or `2 h 35 min`.
    fn clock_answer(self) -> Result<Answer, Error> {
        let seconds = self.amount.scaled(&whole(3600))?;
        let whole = seconds
            .whole()
            .and_then(ToPrimitive::to_u32)
            .ok_or(Error::Imprecise)?;
        let (hours, minutes, seconds) = (whole / 3600, whole / 60 % 60, whole % 60);
        let shown = if self.kind == Kind::Clock {
            let short = format!("{hours}:{minutes:02}");
            if seconds > 0 {
                format!("{short}:{seconds:02}")
            } else {
                short
            }
        } else {
            let parts: Vec<String> = [(hours, "h"), (minutes, "min"), (seconds, "s")]
                .into_iter()
                .filter(|(count, _)| *count > 0)
                .map(|(count, unit)| format!("{count} {unit}"))
                .collect();
            if parts.is_empty() {
                "0 min".to_owned()
            } else {
                parts.join(" ")
            }
        };
        Ok(Answer::new(shown, true))
    }
}

fn hour() -> Unit {
    Unit::named("h")
}
