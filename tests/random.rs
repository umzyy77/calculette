//! Calculations nobody chose.
#![expect(clippy::unwrap_used, reason = "tests")]

use calculette::{Notation, Words, calculate};
use proptest::prelude::*;

/// Pieces that a calculation is made of, in any order.
const PIECES: [&str; 60] = [
    "1", "2.5", "3.500", "0", "1 000", "1e5", "8:40", "+", "-", "*", "/", "^", "!", "%", "(", ")",
    ";", ",", " ", "km", "h", "min", "°C", "°F", "kg", "EUR", "°", "rad", "sin", "sqrt", "lg",
    "max(", "round(", "pi", "e", "→", "→ /", "→ 0.01", "·", "lb", "mod", "é", "′", "²", "9999999",
    "arcsin(", "23:40", "7:15", "24:00", "8 h", "cup_us", "USD", "to", "million", "log", "% of",
    "from", "nothing", "/7:15", "__",
];

/// Words that stand for a sign, a function, a power of ten, nothing, or what
/// has no meaning.
const WORDS: &Words = &[
    ("to", "→"),
    ("million", "e6"),
    ("log", "lg"),
    ("% of", "% ·"),
    ("from", ""),
    ("nothing", "§"),
    ("", "1"),
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20_000))]

    #[test]
    fn no_writing_makes_it_panic(pieces in prop::collection::vec(prop::sample::select(&PIECES[..]), 0..14)) {
        for notation in [Notation::Strict, Notation::Point, Notation::Comma] {
            drop(calculate(&pieces.concat(), notation, WORDS));
            drop(calculate(&pieces.join(" "), notation, WORDS));
        }
    }

    #[test]
    fn no_text_makes_it_panic(text in "\\PC{0,40}") {
        drop(calculate(&text, Notation::Strict, WORDS));
    }

    #[test]
    fn whole_numbers_add_and_multiply(a in -1_000_000_i64..1_000_000, b in -1_000_000_i64..1_000_000, c in -1000_i64..1000) {
        let found = calculate(&format!("({a}) + ({b}) * ({c})"), Notation::Strict, &[]).unwrap();
        prop_assert_eq!(found.text(), (a + b * c).to_string());
        prop_assert!(found.is_exact());
    }

    #[test]
    fn a_length_comes_back_from_any_unit(cents in 1_u32..10_000_000, unit in prop::sample::select(&["km", "mi", "in", "ft", "yd", "nmi", "mm"][..])) {
        let text = format!("{}.{:02}", cents / 100, cents % 100);
        let there = calculate(&format!("({text} m → {unit}) "), Notation::Point, &[]);
        prop_assert!(there.is_err(), "a conversion is only at the end");
        let ratio = calculate(&format!("{text} m / (1 {unit}) * (1 {unit}) → m"), Notation::Point, &[]).unwrap();
        let same = calculate(&format!("{text} m"), Notation::Point, &[]).unwrap();
        prop_assert_eq!(ratio.text(), same.text());
    }
}
