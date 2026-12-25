//! Calculations nobody chose.
#![expect(clippy::unwrap_used, reason = "tests")]

use calculette::{Notation, calculate};
use proptest::prelude::*;

/// Pieces that a calculation is made of, in any order.
const PIECES: [&str; 57] = [
    "1", "2.5", "3.500", "0", "1 000", "1e5", "8:40", "+", "-", "*", "/", "^", "!", "%", "(", ")",
    ";", ",", " ", "km", "h", "min", "°C", "°F", "kg", "€", "°", "rad", "sin", "sqrt", "log",
    "max(", "round(", "pi", "e", "to", "in", "en", "of", "de", "mod", "fraction", "2 dp", "é", "′",
    "²", "9999999", "asin(", "23:40", "7h15", "8 h", "am", "pm", "noon", "from", "à", "24:00",
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20_000))]

    #[test]
    fn no_writing_makes_it_panic(pieces in prop::collection::vec(prop::sample::select(&PIECES[..]), 0..14)) {
        for notation in [Notation::Strict, Notation::Point, Notation::Comma] {
            drop(calculate(&pieces.concat(), notation));
            drop(calculate(&pieces.join(" "), notation));
        }
    }

    #[test]
    fn no_text_makes_it_panic(text in "\\PC{0,40}") {
        drop(calculate(&text, Notation::Strict));
    }

    #[test]
    fn whole_numbers_add_and_multiply(a in -1_000_000_i64..1_000_000, b in -1_000_000_i64..1_000_000, c in -1000_i64..1000) {
        let found = calculate(&format!("({a}) + ({b}) * ({c})"), Notation::Strict).unwrap();
        prop_assert_eq!(found.text(), (a + b * c).to_string());
        prop_assert!(found.is_exact());
    }

    #[test]
    fn a_length_comes_back_from_any_unit(cents in 1_u32..10_000_000, unit in prop::sample::select(&["km", "miles", "pouces", "ft", "yd", "nmi", "mm"][..])) {
        let text = format!("{}.{:02}", cents / 100, cents % 100);
        let there = calculate(&format!("({text} m to {unit}) "), Notation::Point);
        prop_assert!(there.is_err(), "a conversion is only at the end");
        let ratio = calculate(&format!("{text} m / (1 {unit}) * (1 {unit}) to m"), Notation::Point).unwrap();
        let same = calculate(&format!("{text} m"), Notation::Point).unwrap();
        prop_assert_eq!(ratio.text(), same.text());
    }
}
