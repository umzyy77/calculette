//! Times of day, and the time between two of them.
//!
//! A time of day is a place on a circle of 24 hours, and a duration is a
//! number: a place and a duration make a place, two places make a duration,
//! and two places never add up. A place keeps the days passed since the first
//! one, so nothing is lost at midnight.

use num_rational::BigRational;
use num_traits::{Signed, ToPrimitive};

use super::{Kind, Value};
use crate::number::whole;
use crate::unit::{TIME, Unit};
use crate::{Answer, Error};

const DAY: i64 = 24 * 3600;

impl Value {
    /// `8:40`. 24:00 is the midnight that ends the day.
    pub(crate) fn clock(hours: BigRational) -> Result<Self, Error> {
        if hours > whole(24) {
            return Err(Error::Ambiguous(
                "24 h 30 min".to_owned(),
                "0:30".to_owned(),
            ));
        }
        Ok(Self::new(hours.into(), hour(), Kind::Clock))
    }

    /// Whether it can begin or end a time: `23:40`, or `23h40` as French
    /// writes it.
    pub(crate) fn is_place(&self) -> bool {
        self.kind == Kind::Clock || self.is_hours()
    }

    /// `8 h` as it is written, no longer than a day.
    fn is_hours(&self) -> bool {
        self.kind == Kind::Written
            && self.unit == hour()
            && !self.amount.value.is_negative()
            && self.amount.value <= whole(24)
    }

    /// The time from `self` to `end`, the next day when it comes before.
    pub(crate) fn until(self, end: &Self) -> Result<Self, Error> {
        let mut hours = end.amount.plus(&self.amount.negated())?;
        if hours.value.is_negative() {
            hours = hours.plus(&24.into())?;
        }
        if super::is_zero(&hours) {
            return Err(Error::Ambiguous("0 h".to_owned(), "24 h".to_owned()));
        }
        Ok(Self::new(hours, hour(), Kind::Lapse))
    }

    /// `11:15 - 8:40`, `14:30 + 2 h`.
    pub(super) fn at_clock(self, other: Self, adds: bool) -> Result<Self, Error> {
        let kind = match (self.kind, other.kind) {
            (Kind::Clock, Kind::Clock) if !adds => {
                self.comes_after(&other)?;
                Kind::Lapse
            }
            (Kind::Clock, Kind::Plain | Kind::Written | Kind::Lapse)
                if other.unit.measures(TIME) =>
            {
                Kind::Clock
            }
            _ => return Err(Error::Unexpected("time of day".to_owned())),
        };
        let other = other.into_unit(&hour())?.amount;
        let other = if adds { other } else { other.negated() };
        Ok(Self::new(self.amount.plus(&other)?, hour(), kind))
    }

    /// Fails when `self - other` goes back in time: `7:15 - 23:40` is a night
    /// for most, and `7h15 - 23h40` too.
    pub(super) fn comes_after(&self, other: &Self) -> Result<(), Error> {
        let clocks = self.kind == Kind::Clock && other.kind == Kind::Clock;
        if !(clocks || self.is_hours() && other.is_hours())
            || self.amount.compared(&other.amount)?.is_ge()
        {
            return Ok(());
        }
        let shown = |value: &Self| Self::new(value.amount.clone(), hour(), Kind::Clock).answer();
        let (end, start) = (shown(self)?, shown(other)?);
        let (end, start) = (end.text(), start.text());
        Err(Error::Ambiguous(
            format!("{start} to {end}"),
            if clocks {
                format!("{end} to {start}")
            } else {
                format!("-({start} - {end})")
            },
        ))
    }

    /// `16:30`, `7:40 (+1 day)` or `2 h 35 min`, to the second.
    pub(super) fn clock_answer(&self) -> Result<Answer, Error> {
        let seconds = self.amount.scaled(&self.unit.scale())?;
        let rounded = seconds.rounded(BigRational::round)?;
        let total = rounded
            .whole()
            .and_then(ToPrimitive::to_i64)
            .ok_or(Error::TooLarge)?;
        let exact = seconds.is_exact() && seconds.value == rounded.value;
        let parts = |total: i64| (total / 3600, total / 60 % 60, total % 60);
        if self.kind == Kind::Lapse {
            let (hours, minutes, seconds) = parts(total);
            let shown: Vec<String> = [(hours, "h"), (minutes, "min"), (seconds, "s")]
                .into_iter()
                .filter(|(count, _)| *count > 0)
                .map(|(count, unit)| format!("{count} {unit}"))
                .collect();
            return Ok(Answer::new(shown.join(" "), exact));
        }
        let (hours, minutes, seconds) = parts(total.rem_euclid(DAY));
        let seconds = if seconds > 0 {
            format!(":{seconds:02}")
        } else {
            String::new()
        };
        let days = match total.div_euclid(DAY) {
            0 => String::new(),
            days @ (1 | -1) => format!(" ({days:+} day)"),
            days => format!(" ({days:+} days)"),
        };
        let shown = format!("{hours}:{minutes:02}{seconds}{days}");
        Ok(Answer::new(shown, exact))
    }
}

fn hour() -> Unit {
    Unit::named("h")
}
