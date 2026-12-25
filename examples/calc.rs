//! One calculation per line, `S`, `P` or `C` first for its notation, with some
//! words of English and French: what an application gives, and this crate does
//! not know.
#![expect(clippy::print_stdout, reason = "a command line tool")]

use std::io::BufRead as _;

use calculette::{Notation, Words, calculate};

#[rustfmt::skip]
const WORDS: &Words = &[
    ("plus", "+"), ("minus", "-"), ("moins", "-"), ("times", "*"), ("fois", "*"), ("x", "*"),
    ("multiplied by", "*"), ("multiplié par", "*"), ("per", "/"), ("par", "/"), ("over", "/"),
    ("divided by", "/"), ("divisé par", "/"), ("to", "→"), ("into", "→"), ("as", "→"),
    ("en", "→"), ("vers", "→"), ("dans", "→"), ("until", "→"), ("à", "→"), ("% of", "% ·"),
    ("% de", "% ·"), ("% du", "% ·"), ("% des", "% ·"), ("percent of", "% ·"), ("percent", "%"),
    ("from", ""), ("to fraction", "→ /"), ("en fraction", "→ /"), ("to a fraction", "→ /"),
    ("modulo", "mod"), ("thousand", "e3"), ("mille", "e3"), ("million", "e6"), ("millions", "e6"),
    ("milliard", "e9"), ("milliards", "e9"), ("square root of", "sqrt"),
    ("racine carrée de", "sqrt"), ("racine de", "sqrt"), ("racine", "sqrt"), ("arrondi", "round"),
    ("asin", "arcsin"), ("acos", "arccos"), ("atan", "arctan"), ("log", "lg"), ("noon", "12:00"),
    ("midi", "12:00"), ("midnight", "0:00"), ("minuit", "0:00"), ("metre", "m"), ("metres", "m"),
    ("meter", "m"), ("meters", "m"), ("mètre", "m"), ("mètres", "m"), ("kilometre", "km"),
    ("kilometres", "km"), ("kilometer", "km"), ("kilometers", "km"), ("kilomètre", "km"),
    ("kilomètres", "km"), ("centimetre", "cm"), ("centimetres", "cm"), ("centimeters", "cm"),
    ("centimètre", "cm"), ("centimètres", "cm"), ("inch", "in"), ("inches", "in"), ("pouce", "in"),
    ("pouces", "in"), ("\"", "in"), ("foot", "ft"), ("feet", "ft"), ("pied", "ft"), ("pieds", "ft"),
    ("'", "ft"), ("yard", "yd"), ("yards", "yd"), ("mile", "mi"), ("miles", "mi"), ("acre", "ac"),
    ("acres", "ac"), ("hectare", "ha"), ("hectares", "ha"), ("litre", "L"), ("litres", "L"),
    ("liter", "L"), ("liters", "L"), ("gram", "g"), ("grams", "g"), ("gramme", "g"),
    ("grammes", "g"), ("kilo", "kg"), ("kilos", "kg"), ("kilogram", "kg"), ("kilograms", "kg"),
    ("kilogrammes", "kg"), ("tonne", "t"), ("tonnes", "t"), ("pound", "lb"), ("pounds", "lb"),
    ("livre", "lb"), ("livres", "lb"), ("lbs", "lb"), ("ounce", "oz"), ("ounces", "oz"),
    ("once", "oz"), ("onces", "oz"), ("gallon", "gal_us"), ("gallons", "gal_us"), ("gal", "gal_us"),
    ("pint", "pt_us"), ("pints", "pt_us"), ("cup", "cup_us"), ("cups", "cup_us"),
    ("tasse", "cup_us"), ("tasses", "cup_us"), ("tablespoon", "tbs_us"), ("tablespoons", "tbs_us"),
    ("tbsp", "tbs_us"), ("teaspoon", "tsp_us"), ("teaspoons", "tsp_us"), ("tsp", "tsp_us"),
    ("floz", "foz_us"), ("second", "s"), ("seconds", "s"), ("seconde", "s"), ("secondes", "s"),
    ("sec", "s"), ("minute", "min"), ("minutes", "min"), ("hour", "h"), ("hours", "h"),
    ("heure", "h"), ("heures", "h"), ("hr", "h"), ("hrs", "h"), ("day", "d"), ("days", "d"),
    ("jour", "d"), ("jours", "d"), ("j", "d"), ("week", "wk"), ("weeks", "wk"), ("semaine", "wk"),
    ("semaines", "wk"), ("degree", "°"), ("degrees", "°"), ("degré", "°"), ("degrés", "°"),
    ("celsius", "°C"), ("° C", "°C"), ("° F", "°F"), ("C", "°C"), ("fahrenheit", "°F"), ("F", "°F"), ("radian", "rad"),
    ("radians", "rad"), ("byte", "B"), ("bytes", "B"), ("octet", "B"), ("octets", "B"), ("o", "B"),
    ("bits", "bit"), ("€", "EUR"), ("euro", "EUR"), ("euros", "EUR"), ("$", "USD"),
    ("dollar", "USD"), ("dollars", "USD"), ("£", "GBP"), ("¥", "JPY"), ("yen", "JPY"),
    ("mph", "mi/h"), ("kmh", "km/h"), ("kph", "km/h"), ("US cup", "cup_us"), ("US cups", "cup_us"),
    ("degrees celsius", "°C"), ("degrees fahrenheit", "°F"), ("to 0 dp", "→ 1"),
    ("en 0 décimales", "→ 1"), ("to 0 decimals", "→ 1"), ("to 1 dp", "→ 0.1"),
    ("en 1 décimales", "→ 0.1"), ("to 1 decimals", "→ 0.1"), ("to 2 dp", "→ 0.01"),
    ("en 2 décimales", "→ 0.01"), ("to 2 decimals", "→ 0.01"),
    ("to 3 dp", "→ 0.001"), ("en 3 décimales", "→ 0.001"),
    ("to 3 decimals", "→ 0.001"), ("to 4 dp", "→ 0.0001"),
    ("en 4 décimales", "→ 0.0001"), ("to 4 decimals", "→ 0.0001"), ("to 5 dp", "→ 0.00001"),
    ("en 5 décimales", "→ 0.00001"), ("to 5 decimals", "→ 0.00001"),
    ("to 6 dp", "→ 0.000001"), ("en 6 décimales", "→ 0.000001"),
    ("to 6 decimals", "→ 0.000001"), ("to 7 dp", "→ 0.0000001"),
    ("en 7 décimales", "→ 0.0000001"), ("to 7 decimals", "→ 0.0000001"),
    ("to 8 dp", "→ 0.00000001"), ("en 8 décimales", "→ 0.00000001"),
    ("to 8 decimals", "→ 0.00000001"), ("to 9 dp", "→ 0.000000001"),
    ("en 9 décimales", "→ 0.000000001"), ("to 9 decimals", "→ 0.000000001"),
    ("to 10 dp", "→ 0.0000000001"),
    ("en 10 décimales", "→ 0.0000000001"), ("to 10 decimals", "→ 0.0000000001"),
    ("to 11 dp", "→ 0.00000000001"),
    ("en 11 décimales", "→ 0.00000000001"), ("to 11 decimals", "→ 0.00000000001"),
    ("to 12 dp", "→ 0.000000000001"),
    ("en 12 décimales", "→ 0.000000000001"), ("to 12 decimals", "→ 0.000000000001"),
];

fn main() -> std::io::Result<()> {
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let (notation, text) = line.split_at_checked(1).unwrap_or(("S", ""));
        let notation = match notation {
            "P" => Notation::Point,
            "C" => Notation::Comma,
            _ => Notation::Strict,
        };
        match calculate(text, notation, WORDS) {
            Ok(answer) => println!("{answer}"),
            Err(error) => println!("! {error}"),
        }
    }
    Ok(())
}
