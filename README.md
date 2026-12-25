# calculette

An exact calculator with units, in Rust, that reads French and English, and
refuses what is ambiguous instead of guessing. Made for assistants, where a
wrong number said with confidence is worse than none.

```rust
use calculette::{Notation, calculate};

calculate("17,5 % de 2 349,90 €", Notation::Comma)?; // = 411.2325 €
calculate("437 km / 5 heures", Notation::Comma)?;    // = 87.4 km/h
calculate("3h45 * 2", Notation::Comma)?;             // = 7.5 h
calculate("de 23h40 à 7h15", Notation::Comma)?;      // = 7 h 35 min
calculate("22:00 + 9 h", Notation::Comma)?;          // = 7:00 (+1 day)
calculate("1/3", Notation::Comma)?;                  // ≈ 0.3333333333
```

- **Exact**: numbers are fractions. Roots, sines and logarithms carry how far
  they may be from the true value; a result whose digits are not certain is
  refused. `=` is exact or rounded as asked, `≈` left digits out.
- **Never a guess**: `100 / 5 kg`, `sin(30)`, `20 °C * 2`, `1 / 2 cup` and
  `8 / 2(2+2)` are errors that say how to write them.
- **Numbers as people write them**: `1 250,5`, `1.250.000`, `1,250.50`.
  `3.500` is 3500 in French and 3.5 in English: `Notation` settles it, and
  `Notation::Strict` refuses it.
- **Times of day** pass midnight: `23:40 to 7:15`, `11 pm to 7 am`,
  `(8:40 to midi) * 5`. `7:15 - 23:40` goes back in time, and is refused with
  how to write it.
- **Bounded**: a length, a depth and a size limit, so no text makes it hang.

`log` is in base 10. No exchange rates, no dates, no variables. Cups, pints and gallons are
American, and a `livre` is a pound of 453.59 g.

Built on `num-rational` and `astro-float`. Licensed under MIT or Apache-2.0,
at your option.
