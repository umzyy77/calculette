//! The units known, by their names in French and in English.

use num_rational::BigRational;
use num_traits::Zero;

use super::{Base, Dimension, KINDS};
use crate::number::constant;

/// What may be put before a unit.
#[derive(Clone, Copy)]
enum Prefix {
    /// Nothing: there is no kilomile.
    No,
    /// `k` and `kilo`, down to nano.
    Thousands,
    /// `k`, `M`, `G`, `T`: `ct` is cents, no hundredth of a tonne.
    Large,
    /// Those of [`Prefix::Large`], and `Ki`: `dB` is no tenth of a byte.
    Data,
}

/// A unit: its symbols, the first one shown; its names; its size; what it
/// measures.
struct Known(
    &'static [&'static str],
    &'static [&'static str],
    &'static str,
    &'static [(usize, i32)],
    Prefix,
);

const PREFIXES: [(&str, &[&str], &str); 12] = [
    ("T", &["tera", "téra"], "1000000000000"),
    ("G", &["giga"], "1000000000"),
    ("M", &["mega", "méga"], "1000000"),
    ("k", &["kilo"], "1000"),
    ("h", &["hecto"], "100"),
    ("da", &["deca", "déca"], "10"),
    ("d", &["deci", "déci"], "0.1"),
    ("c", &["centi"], "0.01"),
    ("m", &["milli"], "0.001"),
    ("µ", &["micro"], "0.000001"),
    ("u", &[], "0.000001"),
    ("n", &["nano"], "0.000000001"),
];
/// How many of [`PREFIXES`] are of a thousand and more.
const LARGE: usize = 4;
const BINARY: [(&str, &[&str], &str); 4] = [
    ("Ki", &["kibi"], "1024"),
    ("Mi", &["mebi"], "1048576"),
    ("Gi", &["gibi"], "1073741824"),
    ("Ti", &["tebi"], "1099511627776"),
];

const LENGTH: &[(usize, i32)] = &[(0, 1)];
const AREA: &[(usize, i32)] = &[(0, 2)];
const VOLUME: &[(usize, i32)] = &[(0, 3)];
const MASS: &[(usize, i32)] = &[(1, 1)];
const TIME: &[(usize, i32)] = &[(super::TIME, 1)];
const HEAT: &[(usize, i32)] = &[(super::HEAT, 1)];
const DATA: &[(usize, i32)] = &[(7, 1)];
const ANGLE: &[(usize, i32)] = &[(super::ANGLE, 1)];
const SPEED: &[(usize, i32)] = &[(0, 1), (2, -1)];
const FORCE: &[(usize, i32)] = &[(1, 1), (0, 1), (2, -2)];
const PRESSURE: &[(usize, i32)] = &[(1, 1), (0, -1), (2, -2)];
const ENERGY: &[(usize, i32)] = &[(1, 1), (0, 2), (2, -2)];
const POWER: &[(usize, i32)] = &[(1, 1), (0, 2), (2, -3)];

use Prefix::{Data, Large, No, Thousands};

const KNOWN: &[Known] = &[
    Known(
        &["m"],
        &["metre", "metres", "meter", "meters", "mètre", "mètres"],
        "1",
        LENGTH,
        Thousands,
    ),
    Known(
        &["in"],
        &["inch", "inches", "pouce", "pouces"],
        "0.0254",
        LENGTH,
        No,
    ),
    Known(
        &["ft"],
        &["foot", "feet", "pied", "pieds"],
        "0.3048",
        LENGTH,
        No,
    ),
    Known(&["yd"], &["yard", "yards"], "0.9144", LENGTH, No),
    Known(&["mi"], &["mile", "miles"], "1609.344", LENGTH, No),
    Known(&["nmi"], &[], "1852", LENGTH, No),
    Known(&["ha"], &["hectare", "hectares"], "10000", AREA, No),
    Known(&["acre"], &["acres"], "4046.8564224", AREA, No),
    Known(
        &["L", "l"],
        &["litre", "litres", "liter", "liters"],
        "0.001",
        VOLUME,
        Thousands,
    ),
    Known(
        &["US gal", "gal"],
        &["gallon", "gallons"],
        "0.003785411784",
        VOLUME,
        No,
    ),
    Known(&["US pt"], &["pint", "pints"], "0.000473176473", VOLUME, No),
    Known(&["US fl oz", "floz"], &[], "0.0000295735295625", VOLUME, No),
    Known(
        &["US cup"],
        &["cup", "cups", "tasse", "tasses"],
        "0.0002365882365",
        VOLUME,
        No,
    ),
    Known(
        &["US tbsp", "tbsp"],
        &["tablespoon", "tablespoons"],
        "0.00001478676478125",
        VOLUME,
        No,
    ),
    Known(
        &["US tsp", "tsp"],
        &["teaspoon", "teaspoons"],
        "0.00000492892159375",
        VOLUME,
        No,
    ),
    Known(
        &["g"],
        &["gram", "grams", "gramme", "grammes"],
        "0.001",
        MASS,
        Thousands,
    ),
    Known(&["kg"], &["kilo", "kilos"], "1", MASS, No),
    Known(&["t"], &["tonne", "tonnes"], "1000", MASS, Large),
    Known(&["q"], &["quintal", "quintaux"], "100", MASS, No),
    Known(
        &["lb", "lbs"],
        &["pound", "pounds", "livre", "livres"],
        "0.45359237",
        MASS,
        No,
    ),
    Known(
        &["oz"],
        &["ounce", "ounces", "once", "onces"],
        "0.028349523125",
        MASS,
        No,
    ),
    Known(&["st"], &["stone", "stones"], "6.35029318", MASS, No),
    Known(
        &["s", "sec"],
        &["second", "seconds", "seconde", "secondes"],
        "1",
        TIME,
        Thousands,
    ),
    Known(
        &["min", "mins", "mn"],
        &["minute", "minutes"],
        "60",
        TIME,
        No,
    ),
    Known(
        &["h", "hr", "hrs"],
        &["hour", "hours", "heure", "heures"],
        "3600",
        TIME,
        No,
    ),
    Known(
        &["d", "j"],
        &["day", "days", "jour", "jours"],
        "86400",
        TIME,
        No,
    ),
    Known(
        &["week"],
        &["weeks", "semaine", "semaines"],
        "604800",
        TIME,
        No,
    ),
    Known(&["K"], &["kelvin", "kelvins"], "1", HEAT, Thousands),
    Known(&["°C", "C", "degC"], &["celsius"], "1", HEAT, No),
    Known(&["°F", "F", "degF"], &["fahrenheit"], "5/9", HEAT, No),
    Known(
        &["A"],
        &["ampere", "amperes", "ampère", "ampères", "amp", "amps"],
        "1",
        &[(4, 1)],
        Thousands,
    ),
    Known(&["mol"], &["mole", "moles"], "1", &[(5, 1)], Thousands),
    Known(&["bit"], &["bits"], "1", DATA, Data),
    Known(
        &["B", "o"],
        &["byte", "bytes", "octet", "octets"],
        "8",
        DATA,
        Data,
    ),
    Known(
        &["°", "deg"],
        &["degree", "degrees", "degré", "degrés"],
        "1",
        ANGLE,
        No,
    ),
    Known(
        &["rad"],
        &["radian", "radians"],
        // 130 decimals of pi: more digits than what is computed from it.
        "180/3.1415926535897932384626433832795028841971693993751058209749445923078164062862089986280348253421170679821480865132823066470938446095",
        ANGLE,
        No,
    ),
    Known(&["turn"], &["turns", "tour", "tours"], "360", ANGLE, No),
    Known(&["mph"], &[], "0.44704", SPEED, No),
    Known(
        &["kn"],
        &["knot", "knots", "noeud", "noeuds", "nœud", "nœuds"],
        "1852/3600",
        SPEED,
        No,
    ),
    Known(&["km/h", "kmh", "kph"], &[], "1000/3600", SPEED, No),
    Known(&["Hz"], &["hertz"], "1", &[(2, -1)], Thousands),
    Known(&["N"], &["newton", "newtons"], "1", FORCE, Thousands),
    Known(&["Pa"], &["pascal", "pascals"], "1", PRESSURE, Thousands),
    Known(&["bar"], &["bars"], "100000", PRESSURE, Thousands),
    Known(
        &["atm"],
        &["atmosphere", "atmospheres"],
        "101325",
        PRESSURE,
        No,
    ),
    Known(&["psi"], &[], "44482216152605/6451600000", PRESSURE, No),
    Known(&["mmHg"], &[], "133.322387415", PRESSURE, No),
    Known(&["J"], &["joule", "joules"], "1", ENERGY, Thousands),
    Known(
        &["Wh"],
        &["wattheure", "wattheures"],
        "3600",
        ENERGY,
        Thousands,
    ),
    Known(
        &["cal"],
        &["calorie", "calories"],
        "4.184",
        ENERGY,
        Thousands,
    ),
    Known(&["W"], &["watt", "watts"], "1", POWER, Thousands),
    Known(&["hp"], &["horsepower"], "745.69987158227022", POWER, No),
    Known(&["ch"], &["chevaux", "cheval"], "735.49875", POWER, No),
    Known(
        &["V"],
        &["volt", "volts"],
        "1",
        &[(1, 1), (0, 2), (2, -3), (4, -1)],
        Thousands,
    ),
    Known(
        &["Ω"],
        &["ohm", "ohms"],
        "1",
        &[(1, 1), (0, 2), (2, -3), (4, -2)],
        Thousands,
    ),
    Known(&["€", "EUR"], &["euro", "euros"], "1", &[(9, 1)], No),
    Known(&["$", "USD"], &["dollar", "dollars"], "1", &[(10, 1)], No),
    Known(&["£", "GBP"], &[], "1", &[(11, 1)], No),
    Known(&["CHF"], &[], "1", &[(12, 1)], No),
    Known(&["JPY", "¥"], &["yen", "yens"], "1", &[(13, 1)], No),
    Known(&["CAD"], &[], "1", &[(14, 1)], No),
];

/// Words that name two units, and how to write each.
const TWO_WAYS: [(&[&str], &str, &str); 6] = [
    // The « calories » of a meal are kilocalories.
    (&["calorie", "calories"], "kcal", "cal"),
    (&["pinte", "pintes"], "0.5 L", "0.473 L"),
    (&["mille", "milles"], "nmi", "miles"),
    (&["franc", "francs"], "CHF", "no unit"),
    (&["ton", "tons"], "tonnes", "2000 lb"),
    (&["billion", "billions"], "10^9", "10^12"),
];

/// How to write `word`, when it names two units.
pub(crate) fn two_ways(word: &str) -> Option<(&'static str, &'static str)> {
    let lower = word.to_lowercase();
    TWO_WAYS
        .iter()
        .find(|(words, _, _)| words.contains(&lower.as_str()))
        .map(|(_, one, other)| (*one, *other))
}

/// The unit called `word`: a symbol as it is written, since mW is not MW, or
/// a name in any case.
pub(crate) fn find(word: &str) -> Option<Base> {
    let lower = word.to_lowercase();
    alone(word, &lower)
        .or_else(|| prefixed(word, &lower))
        // `KB`.
        .or_else(|| {
            let kilo = format!("k{}", word.strip_prefix('K')?);
            prefixed(&kilo, &lower)
        })
        // `KM`, `LB`, but not `K`, nor `MM` or `NM`, which are not `mm` and `nm`.
        .or_else(|| {
            (lower != word && lower.len() > 1 && !lower.starts_with(['m', 'n', 'u']))
                .then(|| find(&lower))
                .flatten()
        })
}

fn alone(word: &str, lower: &str) -> Option<Base> {
    KNOWN
        .iter()
        .find(|known| known.0.contains(&word) || known.1.contains(&lower))
        .and_then(|known| base(known, "", "1"))
}

fn prefixed(word: &str, lower: &str) -> Option<Base> {
    KNOWN.iter().find_map(|known| {
        let (decimal, binary) = match known.4 {
            No => (0, 0),
            Large => (LARGE, 0),
            Data => (LARGE, BINARY.len()),
            Thousands => (PREFIXES.len(), 0),
        };
        let binary = BINARY.iter().take(binary);
        PREFIXES
            .iter()
            .take(decimal)
            .chain(binary)
            .find_map(|(short, long, size)| {
                let symbol = word
                    .strip_prefix(short)
                    .is_some_and(|rest| known.0.contains(&rest));
                let name = long.iter().any(|long| {
                    lower
                        .strip_prefix(long)
                        .is_some_and(|rest| known.1.contains(&rest))
                });
                (symbol || name).then(|| base(known, short, size)).flatten()
            })
    })
}

fn base(known: &Known, prefix: &str, size: &str) -> Option<Base> {
    let symbol = known.0.first()?;
    let mut dimension: Dimension = [0; KINDS];
    for (kind, power) in known.3 {
        *dimension.get_mut(*kind)? = *power;
    }
    Some(Base {
        symbol: format!("{prefix}{symbol}"),
        scale: constant(known.2) * constant(size),
        zero: match *symbol {
            "°C" => constant("273.15"),
            "°F" => constant("45967/180"),
            _ => BigRational::zero(),
        },
        dimension,
    })
}
