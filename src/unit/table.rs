//! The units known, by their symbols alone: those of the SI brochure and of
//! ISO 80000, the customary ones of UCUM (`cup_us`), the currencies of
//! ISO 4217.

use num_rational::BigRational;
use num_traits::{One, Zero};

use super::{ANGLE as DEGREES, Base, Dimension, HEAT as KELVINS, KINDS, MONEY, TIME as SECONDS};
use crate::number::{constant, shifted};

/// What may be put before a unit.
#[derive(Clone, Copy)]
enum Prefix {
    /// Nothing: there is no kilomile.
    No,
    /// `k`, and down to `n`.
    All,
    /// `k` and more: `ct` is no hundredth of a tonne.
    Large,
    /// Those of [`Prefix::Large`], and `Ki`: `dB` is no tenth of a byte.
    Data,
}

/// A unit: its symbols, the first one shown; its size; what it measures.
struct Known(
    &'static [&'static str],
    &'static str,
    &'static [(usize, i32)],
    Prefix,
);

/// The prefixes of the SI and their powers of ten. Not the smallest ones:
/// `pm` and `am` are half days for most.
const PREFIXES: [(&str, isize); 18] = [
    ("Q", 30),
    ("R", 27),
    ("Y", 24),
    ("Z", 21),
    ("E", 18),
    ("P", 15),
    ("T", 12),
    ("G", 9),
    ("M", 6),
    ("k", 3),
    ("h", 2),
    ("da", 1),
    ("d", -1),
    ("c", -2),
    ("m", -3),
    ("µ", -6),
    ("u", -6),
    ("n", -9),
];
/// How many of [`PREFIXES`] are of a thousand and more.
const LARGE: usize = 10;
/// The prefixes of IEC 80000-13, each 1024 times the one before.
const BINARY: [&str; 8] = ["Ki", "Mi", "Gi", "Ti", "Pi", "Ei", "Zi", "Yi"];

const LENGTH: &[(usize, i32)] = &[(0, 1)];
const AREA: &[(usize, i32)] = &[(0, 2)];
const VOLUME: &[(usize, i32)] = &[(0, 3)];
const MASS: &[(usize, i32)] = &[(1, 1)];
const TIME: &[(usize, i32)] = &[(SECONDS, 1)];
const HEAT: &[(usize, i32)] = &[(KELVINS, 1)];
const CURRENT: &[(usize, i32)] = &[(4, 1)];
const AMOUNT: &[(usize, i32)] = &[(5, 1)];
const LIGHT: &[(usize, i32)] = &[(6, 1)];
const DATA: &[(usize, i32)] = &[(7, 1)];
const ANGLE: &[(usize, i32)] = &[(DEGREES, 1)];
const PRESSURE: &[(usize, i32)] = &[(1, 1), (0, -1), (2, -2)];
const ENERGY: &[(usize, i32)] = &[(1, 1), (0, 2), (2, -2)];

use Prefix::{All, Data, Large, No};

#[rustfmt::skip]
const KNOWN: &[Known] = &[
    Known(&["m"], "1", LENGTH, All),
    Known(&["s"], "1", TIME, All),
    Known(&["A"], "1", CURRENT, All),
    Known(&["K"], "1", HEAT, All),
    Known(&["mol"], "1", AMOUNT, All),
    Known(&["cd"], "1", LIGHT, All),
    Known(&["kg"], "1", MASS, No),
    Known(&["g"], "0.001", MASS, All),
    Known(&["Hz"], "1", &[(2, -1)], All),
    Known(&["N"], "1", &[(1, 1), (0, 1), (2, -2)], All),
    Known(&["Pa"], "1", PRESSURE, All),
    Known(&["J"], "1", ENERGY, All),
    Known(&["W"], "1", &[(1, 1), (0, 2), (2, -3)], All),
    Known(&["C"], "1", &[(2, 1), (4, 1)], All),
    Known(&["V"], "1", &[(1, 1), (0, 2), (2, -3), (4, -1)], All),
    Known(&["F"], "1", &[(1, -1), (0, -2), (2, 4), (4, 2)], All),
    Known(&["Ω"], "1", &[(1, 1), (0, 2), (2, -3), (4, -2)], All),
    Known(&["S"], "1", &[(1, -1), (0, -2), (2, 3), (4, 2)], All),
    Known(&["Wb"], "1", &[(1, 1), (0, 2), (2, -2), (4, -1)], All),
    Known(&["T"], "1", &[(1, 1), (2, -2), (4, -1)], All),
    Known(&["H"], "1", &[(1, 1), (0, 2), (2, -2), (4, -2)], All),
    Known(&["°C"], "1", HEAT, No),
    Known(&["°", "deg"], "1", ANGLE, No),
    Known(&["′"], "1/60", ANGLE, No),
    Known(&["″"], "1/3600", ANGLE, No),
    // 130 decimals of pi: more digits than what is computed from it.
    Known(&["rad"], "180/3.1415926535897932384626433832795028841971693993751058209749445923078164062862089986280348253421170679821480865132823066470938446095", ANGLE, No),
    Known(&["tr"], "360", ANGLE, No),
    Known(&["min"], "60", TIME, No),
    Known(&["h"], "3600", TIME, No),
    Known(&["d"], "86400", TIME, No),
    Known(&["wk"], "604800", TIME, No),
    Known(&["ha"], "10000", AREA, No),
    Known(&["L", "l"], "0.001", VOLUME, All),
    Known(&["t"], "1000", MASS, Large),
    Known(&["eV"], "0.0000000000000000001602176634", ENERGY, All),
    Known(&["Wh"], "3600", ENERGY, All),
    Known(&["cal"], "4.184", ENERGY, All),
    Known(&["bar"], "100000", PRESSURE, All),
    Known(&["atm"], "101325", PRESSURE, No),
    Known(&["mmHg"], "133.322387415", PRESSURE, No),
    Known(&["bit"], "1", DATA, Data),
    Known(&["B"], "8", DATA, Data),
    Known(&["in"], "0.0254", LENGTH, No),
    Known(&["ft"], "0.3048", LENGTH, No),
    Known(&["yd"], "0.9144", LENGTH, No),
    Known(&["mi"], "1609.344", LENGTH, No),
    Known(&["nmi"], "1852", LENGTH, No),
    Known(&["ac"], "4046.8564224", AREA, No),
    Known(&["lb"], "0.45359237", MASS, No),
    Known(&["oz"], "0.028349523125", MASS, No),
    Known(&["st"], "6.35029318", MASS, No),
    Known(&["gal_us"], "0.003785411784", VOLUME, No),
    Known(&["pt_us"], "0.000473176473", VOLUME, No),
    Known(&["cup_us"], "0.0002365882365", VOLUME, No),
    Known(&["foz_us"], "0.0000295735295625", VOLUME, No),
    Known(&["tbs_us"], "0.00001478676478125", VOLUME, No),
    Known(&["tsp_us"], "0.00000492892159375", VOLUME, No),
    Known(&["kn"], "1852/3600", &[(0, 1), (2, -1)], No),
    Known(&["psi"], "44482216152605/6451600000", PRESSURE, No),
    Known(&["hp"], "745.69987158227022", &[(1, 1), (0, 2), (2, -3)], No),
    Known(&["°F"], "5/9", HEAT, No),
];

/// The currencies in use: list one of ISO 4217, of 2026-09-17, without the
/// metals and the funds.
#[rustfmt::skip]
pub(super) const CURRENCIES: [&str; 155] = [
    "AED", "AFN", "ALL", "AMD", "AOA", "ARS", "AUD", "AWG", "AZN", "BAM", "BBD", "BDT",
    "BHD", "BIF", "BMD", "BND", "BOB", "BRL", "BSD", "BTN", "BWP", "BYN", "BZD", "CAD",
    "CDF", "CHF", "CLP", "CNY", "COP", "CRC", "CUP", "CVE", "CZK", "DJF", "DKK", "DOP",
    "DZD", "EGP", "ERN", "ETB", "EUR", "FJD", "FKP", "GBP", "GEL", "GHS", "GIP", "GMD",
    "GNF", "GTQ", "GYD", "HKD", "HNL", "HTG", "HUF", "IDR", "ILS", "INR", "IQD", "IRR",
    "ISK", "JMD", "JOD", "JPY", "KES", "KGS", "KHR", "KMF", "KPW", "KRW", "KWD", "KYD",
    "KZT", "LAK", "LBP", "LKR", "LRD", "LSL", "LYD", "MAD", "MDL", "MGA", "MKD", "MMK",
    "MNT", "MOP", "MRU", "MUR", "MVR", "MWK", "MXN", "MYR", "MZN", "NAD", "NGN", "NIO",
    "NOK", "NPR", "NZD", "OMR", "PAB", "PEN", "PGK", "PHP", "PKR", "PLN", "PYG", "QAR",
    "RON", "RSD", "RUB", "RWF", "SAR", "SBD", "SCR", "SDG", "SEK", "SGD", "SHP", "SLE",
    "SOS", "SRD", "SSP", "STN", "SVC", "SYP", "SZL", "THB", "TJS", "TMT", "TND", "TOP",
    "TRY", "TTD", "TWD", "TZS", "UAH", "UGX", "USD", "UYU", "UZS", "VED", "VES", "VND",
    "VUV", "WST", "XAF", "XCD", "XCG", "XOF", "XPF", "YER", "ZAR", "ZMW", "ZWG",
];

/// The unit of this symbol, as it is written: mW is not MW.
pub(crate) fn find(symbol: &str) -> Option<Base> {
    if let Some(at) = CURRENCIES.iter().position(|code| *code == symbol) {
        let money = [(MONEY + at, 1)];
        return measured(symbol.to_owned(), "1", BigRational::one(), &money);
    }
    let unit = |rest: &str| KNOWN.iter().find(|known| known.0.contains(&rest));
    if let Some(known) = unit(symbol) {
        return base(known, "", BigRational::one());
    }
    let decimal = PREFIXES
        .iter()
        .enumerate()
        .find_map(|(at, (prefix, power))| {
            let known = unit(symbol.strip_prefix(prefix)?)?;
            let taken = match known.3 {
                No => false,
                All => true,
                Large | Data => at < LARGE,
            };
            taken.then(|| base(known, prefix, shifted(&BigRational::one(), *power)))?
        });
    decimal.or_else(|| {
        BINARY.iter().zip(1_u32..).find_map(|(prefix, thousands)| {
            let known = unit(symbol.strip_prefix(prefix)?)?;
            let size = num_bigint::BigInt::from(1024).pow(thousands);
            matches!(known.3, Data).then(|| base(known, prefix, size.into()))?
        })
    })
}

fn base(known: &Known, prefix: &str, size: BigRational) -> Option<Base> {
    let symbol = format!("{prefix}{}", known.0.first()?);
    measured(symbol, known.1, size, known.2)
}

fn measured(
    symbol: String,
    scale: &str,
    size: BigRational,
    kinds: &[(usize, i32)],
) -> Option<Base> {
    let mut dimension: Dimension = [0; KINDS];
    for (kind, power) in kinds {
        *dimension.get_mut(*kind)? = *power;
    }
    Some(Base {
        scale: constant(scale) * size,
        zero: match symbol.as_str() {
            "°C" => constant("273.15"),
            "°F" => constant("45967/180"),
            _ => BigRational::zero(),
        },
        symbol,
        dimension,
    })
}
