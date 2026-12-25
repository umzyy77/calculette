//! Reads times of day, `8:40`, `11 pm` or `noon`, and the time from one to
//! another, `23:40 to 7:15`.

use num_traits::One;

use super::Parser;
use crate::Error;
use crate::lexer::Token;
use crate::number::whole;
use crate::unit::{self, Unit};
use crate::value::Value;

const NAMED: [(&str, u32); 4] = [("noon", 12), ("midi", 12), ("midnight", 0), ("minuit", 0)];
/// The halves of a day, and the hour that begins them.
const HALVES: [(&str, u32); 2] = [("am", 0), ("pm", 12)];
/// The words that may come before the first of two times.
const FROM: [&str; 2] = ["from", "de"];
/// The words between two times.
const TO: [&str; 3] = ["to", "à", "until"];

fn hour_of(word: Option<&Token>, among: &[(&str, u32)]) -> Option<u32> {
    let Some(Token::Word(word)) = word else {
        return None;
    };
    let (_, hour) = among
        .iter()
        .find(|(name, _)| word.eq_ignore_ascii_case(name))?;
    Some(*hour)
}

impl Parser<'_> {
    /// A time of day, when one is written here.
    pub(super) fn clock(&mut self) -> Result<Option<Value>, Error> {
        if let Some(hour) = hour_of(self.rest.first(), &NAMED) {
            self.advance();
            return Value::clock(whole(hour)).map(Some);
        }
        let half = hour_of(self.rest.get(1), &HALVES);
        let hours = match (self.rest.first(), half) {
            (Some(Token::Clock(hours)), _) => hours.clone(),
            (Some(Token::Number(hours)), Some(_)) if hours.is_integer() => hours.clone(),
            _ => return Ok(None),
        };
        self.advance();
        let Some(half) = half else {
            return Value::clock(hours).map(Some);
        };
        // 0:30 am and 13 pm are no times.
        if hours < One::one() || hours >= whole(13) {
            return Err(self.missing());
        }
        self.advance();
        Value::clock(hours % whole(12) + whole(half)).map(Some)
    }

    /// A term of a sum: a product, or the time from one time to another.
    /// `alone` when no other term could go with its first time.
    pub(super) fn term(&mut self, alone: bool) -> Result<Value, Error> {
        let from = self
            .word()
            .is_some_and(|word| FROM.contains(&word.as_str()));
        if from {
            self.advance();
        }
        let start = self.product()?;
        if !(start.is_place() && self.reaches_place()) {
            return if from { Err(self.missing()) } else { Ok(start) };
        }
        self.advance();
        let end = self.value()?;
        if !end.is_place() {
            return Err(Error::Unexpected(end.unit.to_string()));
        }
        // `8:40 + 1 h to 11:00`.
        if !alone {
            return Err(Error::Ambiguous(
                "(… + …) to …".to_owned(),
                "… + (… to …)".to_owned(),
            ));
        }
        start.until(&end)
    }

    /// Whether `to` and another time come next, and not `to min` or `to 2 dp`.
    fn reaches_place(&self) -> bool {
        self.word().is_some_and(|word| TO.contains(&word.as_str()))
            && match self.rest.get(1..) {
                Some([Token::Clock(_) | Token::Sign('('), ..]) => true,
                Some([Token::Number(_), next, ..]) => {
                    hour_of(Some(next), &HALVES).is_some()
                        || matches!(next, Token::Word(word) if unit::find(word).map(Unit::from) == Some(Unit::named("h")))
                }
                Some([next, ..]) => hour_of(Some(next), &NAMED).is_some(),
                _ => false,
            }
    }
}
