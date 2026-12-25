# calculette

An exact calculator with units, in Rust, that knows no language: only the
symbols of science. It refuses what is ambiguous instead of guessing. Made for
assistants, where a wrong number said with confidence is worse than none.

```rust
use calculette::{Notation, calculate};

calculate("17.5 % · 2349.90 EUR", Notation::Point, &[])?; // = 411.2325 EUR
calculate("437 km / 5 h", Notation::Point, &[])?;         // = 87.4 km/h
calculate("23:40/7:15", Notation::Point, &[])?;           // = 7 h 35 min
calculate("22:00 + 9 h", Notation::Point, &[])?;          // = 07:00 +1 d
calculate("1/3", Notation::Point, &[])?;                  // ≈ 0.3333333333
calculate("1/3 → 0.01", Notation::Point, &[])?;           // = 0.33
calculate("0.375 → /", Notation::Point, &[])?;            // = 3/8
```

- **Exact**: numbers are fractions. Roots, sines and logarithms carry how far
  they may be from the true value; a result whose digits are not certain is
  refused. `=` is exact or rounded as asked, `≈` left digits out.
- **Never a guess**: `100 / 5 kg`, `sin(30)`, `20 °C * 2`, `log(8)` and
  `7:15 - 23:40` are errors, with how to write them when it is known.
- **Bounded**: a length, a depth and a size limit, so no text makes it hang.

## Symbols

| What | As in | Such as |
|---|---|---|
| Units and prefixes | SI brochure, IEC 80000-13 | `km`, `°C`, `kWh`, `5°30′`, `KiB` |
| Functions | ISO 80000-2 | `ln`, `lg` (base 10), `lb` (base 2), `arcsin`, `n!` |
| Times of day | ISO 8601, `hh:mm:ss` | `23:40`, `23:40/07:15` |
| Currencies | ISO 4217 | `EUR`, `USD`; no exchange rates |
| Customary units | UCUM | `gal_us`, `cup_us`, `foz_us` |

Beside the standards: `7:15` read as `07:15`, `→` or `->` for what a result is wanted in, `sqrt`,
`cbrt`, `round`, `floor`, `ceil` and `mod`, and `2349 + 20 %` for 20 % more, as
on every calculator. `ft`, `in`, `lb`, `oz` are the international ones, `ac` is
4046.8564224 m² and `mmHg` 133.322387415 Pa. The prefixes smaller than `n` are
not read: `pm` is half a day for most.

## Words

The words of a language belong to the application, as a table: what is written,
and the symbols it stands for.

```rust
let words = [("hours", "h"), ("to", "→"), ("divided by", "/"), ("million", "e6")];
calculate("2 hours to min", Notation::Point, &words)?; // = 120 min
```

`examples/calc.rs` has one for English and French. The errors are an enum, for
the same reason: the sentence is the application's.

Whether `3.500` is 3500 or 3.5 is no matter of symbols: `Notation` settles it,
and `Notation::Strict` refuses it.

Built on `num-rational` and `astro-float`. Licensed under MIT or Apache-2.0,
at your option.
