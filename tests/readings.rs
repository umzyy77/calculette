//! What each way of writing a calculation gives, or why it gives nothing.
#![expect(clippy::unwrap_used, reason = "tests")]

use calculette::{Error, Notation, Undefined, Words, calculate};

/// What an application gives: some words of English and French.
const WORDS: &Words = &[
    ("to", "→"),
    ("en", "→"),
    ("log", "lg"),
    ("divided by", "/"),
    ("% of", "% ·"),
    ("% de", "% ·"),
    ("from", ""),
    ("million", "e6"),
    ("square root of", "sqrt"),
    ("livres", "lb"),
    ("hours", "h"),
    ("j", "d"),
    ("degrees", "°"),
    ("degrees celsius", "°C"),
    ("€", "EUR"),
    ("to 2 dp", "→ 0.01"),
    ("bad", "§"),
];

/// `text`, worked out, as it is shown.
fn shown(text: &str, notation: Notation) -> String {
    calculate(text, notation, &[])
        .map_or_else(|error| format!("! {error}"), |answer| answer.to_string())
}

#[track_caller]
fn all(cases: &[(&str, &str)]) {
    for (text, wanted) in cases {
        assert_eq!(shown(text, Notation::Strict), *wanted, "{text}");
    }
}

#[test]
fn numbers_are_exact() {
    all(&[
        ("0.1 + 0.2", "= 0.3"),
        ("1/3 * 3", "= 1"),
        ("10^20 + 1 - 10^20", "= 1"),
        ("882.03 / 6 → 0.001", "= 147.005"),
        ("round(882.03 / 6; 2)", "= 147.01"),
        ("10.0085 → 0.001", "= 10.009"),
        ("1/3", "≈ 0.3333333333"),
        ("0.99999999999999", "≈ 1"),
        ("0,375 → /", "= 3/8"),
        ("170!", "≈ 7.257415615e306"),
        ("2^100", "= 1267650600228229401496703205376"),
    ]);
}

#[test]
fn numbers_read_as_people_write_them() {
    all(&[
        ("2349,90 * 2", "= 4699.8"),
        ("1 250 000 / 8", "= 156250"),
        ("1.250.000 / 8", "= 156250"),
        ("1,250.50 + 1", "= 1251.5"),
        ("1.250,50 + 1", "= 1251.5"),
        ("0,125 * 8", "= 1"),
        ("3 × 4 + 2", "= 14"),
        ("15 ÷ 4", "= 3.75"),
        ("7 × 8", "= 56"),
        ("√16", "= 4"),
        ("lg(1000)", "= 3"),
        ("log10 100", "= 2"),
        ("lb(8)", "= 3"),
        ("ln(e^2)", "≈ 2"),
        ("log(1000)", "! Ambiguous(\"lg\", \"ln\")"),
        ("arcsin(1)", "= 90°"),
        // Rounded angles are wrong here, by a known amount.
        ("sin(10^22 * 1 rad)", "≈ -0.8522008498"),
        ("tan(355/226 * 1 rad)", "≈ -7497258.1853255871"),
        ("(1 - cos(10^-20 * 1 rad)) * 10^40", "≈ 0.5"),
        ("arcsin(-1)", "= -90°"),
        ("arccos(-1)", "= 180°"),
        ("arccos(1)", "= 0°"),
        ("arccos(1 - 10^-150)", "≈ 0°"),
        ("arctan(-1)", "= -45°"),
        ("arcsin(sqrt(2) * sqrt(2) / 2)", "≈ 90°"),
        ("exp(500)", "≈ 1.403592218e217"),
    ]);
}

#[test]
fn a_number_that_reads_two_ways_follows_the_notation() {
    for (text, point, comma) in [
        ("3.500 * 2", "= 7", "= 7000"),
        ("2,500 * 2", "= 5000", "= 5"),
        ("850 * 1.035", "= 879.75", "= 879750"),
    ] {
        assert!(
            matches!(
                calculate(text, Notation::Strict, &[]),
                Err(Error::Ambiguous(..))
            ),
            "{text}"
        );
        assert_eq!(shown(text, Notation::Point), point);
        assert_eq!(shown(text, Notation::Comma), comma);
    }
    // One number of the calculation contradicts the notation.
    let mixed = calculate("1.250.000 + 897.000", Notation::Point, &[]);
    assert!(matches!(mixed, Err(Error::Ambiguous(..))));
    assert_eq!(shown("1.250.000 + 897.000", Notation::Comma), "= 2147000");
}

#[test]
fn percentages_read_as_people_mean_them() {
    all(&[
        ("17 % · 2349", "= 399.33"),
        ("17% * 2349", "= 399.33"),
        ("2349,90 EUR + 20 %", "= 2819.88 EUR"),
        ("2349 - 35 %", "= 1526.85"),
        ("10% + 5%", "= 15 %"),
        ("100 / 10% · 355", "≈ 2.8169014085"),
        ("1/4 → %", "= 25 %"),
        ("1/3 → % → 0.01", "= 33.33 %"),
        ("round(12.5%)", "= 13 %"),
        ("floor(99.9%)", "= 99 %"),
        ("12.3456% → 0.01", "= 12.35 %"),
    ]);
}

#[test]
fn units_are_carried_and_checked() {
    all(&[
        ("437 km / 5 h", "= 87.4 km/h"),
        ("3 h 45 min * 2", "= 7.5 h"),
        ("3h45 * 2", "= 7.5 h"),
        ("3 ft 5 in → cm", "= 104.14 cm"),
        ("5 in → cm", "= 12.7 cm"),
        ("3 lb → kg", "= 1.36077711 kg"),
        ("0.5 cup_us → cL", "= 11.829411825 cL"),
        ("1/2 cup_us → cL", "= 11.829411825 cL"),
        ("3 * 3/4 h", "= 2.25 h"),
        ("-1/2 km/h", "= -0.5 km/h"),
        ("1/2e1 + 1", "= 1.05"),
        ("6.5 L / 100 km * 420 km", "= 27.3 L"),
        ("50 EUR/h * 35 h", "= 1750 EUR"),
        ("5 mW → W", "= 0.005 W"),
        ("5 MW → W", "= 5000000 W"),
        ("6 m / 2 s^-1", "= 3 m·s"),
        ("5 kg + 3 m", "! Units(\"kg\", \"m\")"),
        ("100 USD → EUR", "! ExchangeRate"),
        ("3 KiB → B", "= 3072 B"),
        ("30°15′36″ → °", "= 30.26°"),
        ("1 T·m2 → Wb", "= 1 Wb"),
        ("90 km/h → m/s", "= 25 m/s"),
    ]);
}

#[test]
fn a_symbol_is_read_as_the_standards_write_it() {
    for text in [
        "5 hours",
        "20 C → °F",
        "2 cup",
        "5 KB",
        "5 KM",
        "60 dB + 60 dB",
        "50 ct",
        "2 G",
        "5′ + 3 ft",
        "$5",
        "11 pm",
        "10 N m → J",
        "5 XAU",
        "SIN(0)",
    ] {
        assert!(calculate(text, Notation::Strict, &[]).is_err(), "{text}");
    }
    all(&[
        ("5 mW/mW", "= 5"),
        ("1 TWh → J", "= 3600000000000000 J"),
        ("2 kcal → J", "= 8368 J"),
        ("10 N·m → J", "= 10 J"),
        ("5 C / 2 s → A", "= 2.5 A"),
        ("3 CHF * 2", "= 6 CHF"),
    ]);
}

#[test]
fn the_words_of_a_language_are_the_applications() {
    for (text, wanted) in [
        ("17 % de 2349,90 €", "= 399.483 EUR"),
        ("100 / 10 %  OF 355", "≈ 2.8169014085"),
        ("15 divided  by 4", "= 3.75"),
        ("from 23:40 to 7:15", "= 7 h 35 min"),
        ("1/2 million * 3", "= 1500000"),
        ("Square Root of 16", "= 4"),
        ("log(1000)", "= 3"),
        ("log10 100", "= 2"),
        ("1/3 to 2 dp", "= 0.33"),
        ("20 degrees Celsius to °F", "= 68 °F"),
        ("sin(30 degrees)", "= 0.5"),
        ("3 livres en g", "= 1360.77711 g"),
        // A letter alone keeps its case: a day is no joule.
        ("2 j to h", "= 48 h"),
        ("2 J → N·m", "= 2 N·m"),
        ("3^2 million", "! Unexpected(\"e6\")"),
        ("million", "! Unexpected(\"e6\")"),
        ("3 bad", "! Unexpected(\"§\")"),
        ("5 hoursx", "! Unknown(\"hoursx\")"),
    ] {
        let found = calculate(text, Notation::Strict, WORDS)
            .map_or_else(|error| format!("! {error}"), |answer| answer.to_string());
        assert_eq!(found, wanted, "{text}");
    }
    // Words that stand for nothing at all never make it turn forever.
    let empty: &Words = &[("", "1"), (" ", "2")];
    assert!(calculate("3 + 4", Notation::Strict, empty).is_ok());
}

#[test]
fn temperatures_are_readings_or_differences_never_both() {
    all(&[
        ("20 °C → °F", "= 68 °F"),
        ("300 K → °C", "= 26.85 °C"),
        ("-273.15 °C → K", "= 0 K"),
        ("0 K → °F", "= -459.67 °F"),
        ("-300 °C → K", "! Undefined(BelowAbsoluteZero)"),
        ("20 °C - 5 °C", "= 15 °C"),
    ]);
    for text in [
        "20 °C - 5 °C → °F",
        "20 °C * 2",
        "20 °C + 5 °F",
        "20 °C + 10 %",
        "(20 °C)^2",
        "20 °C mod 7 °C",
    ] {
        assert_eq!(
            calculate(text, Notation::Strict, &[]),
            Err(Error::Temperature),
            "{text}"
        );
    }
}

#[test]
fn times_of_day_give_times() {
    all(&[
        ("11:15 - 8:40", "= 2 h 35 min"),
        ("14:30 + 2 h 15 min", "= 16:45"),
        ("8:40 + 11:15", "! TimeOfDay"),
        ("-8:40", "! TimeOfDay"),
        ("8:40 + 10 %", "! TimeOfDay"),
        ("8:40 * 2", "! Ambiguous(\"8 h 40 min\", \"8 min 40 s\")"),
        ("8:40:30 * 2", "! TimeOfDay"),
        ("24:30 + 1 h", "! TimeOfDay"),
        ("8:40 - 8:40", "= 0 h"),
        ("8:40 → 0.1", "! TimeOfDay"),
        ("8:40 + 100 km / (70 km/h)", "≈ 10:05:43"),
        ("11:15 - 8:40 → min", "= 155 min"),
        ("11:15 - 8:40 → 0.01", "= 2.58 h"),
        ("8:40 → min", "= 520 min"),
    ]);
}

#[test]
fn a_time_may_pass_midnight_and_counts_the_days() {
    all(&[
        ("23:40 + 8 h", "= 7:40 +1 d"),
        ("23:59:30 + 45 s", "= 0:00:15 +1 d"),
        ("7:15 - 8 h", "= 23:15 -1 d"),
        ("8:00 + 50 h", "= 10:00 +2 d"),
        ("20:00 + 4 h", "= 0:00 +1 d"),
        ("(23:40 + 8 h) - 23:40", "= 8 h"),
        ("23:40 + 8 h → min", "! Undefined(AnotherDay)"),
    ]);
    let answer = calculate("23:40 + 8 h", Notation::Strict, &[]).unwrap();
    assert_eq!((answer.text(), answer.days()), ("7:40", 1));
}

#[test]
fn an_interval_goes_from_a_time_to_another() {
    all(&[
        ("23:40/7:15", "= 7 h 35 min"),
        ("23:40/07:15 → min", "= 455 min"),
        ("23:40 → 7:15", "= 7 h 35 min"),
        ("8:40/11:15", "= 2 h 35 min"),
        ("20:00/24:00", "= 4 h"),
        ("23:40/7:15 * 5", "= 37 h 55 min"),
        ("(23:40/7:15 - 45 min) * 5", "= 34 h 10 min"),
        ("9:30/12:00 + 14:00/18:00", "= 6 h 30 min"),
        ("22:00/6:00 * 12 EUR/h", "= 96 EUR"),
        (
            "7:15 - 23:40",
            "! Ambiguous(\"23:40/7:15\", \"7:15/23:40\")",
        ),
        ("8:00/8:00", "! Ambiguous(\"0 h\", \"24 h\")"),
    ]);
    for text in [
        "24:30 + 1 h",
        "8:40 / 2",
        "8:40/11:15/13:00",
        "8:40 + 1 h → 11:00",
    ] {
        assert!(calculate(text, Notation::Strict, &[]).is_err(), "{text}");
    }
}

#[test]
fn an_angle_says_its_unit() {
    all(&[
        ("sin(30°)", "= 0.5"),
        ("sin(pi/6)", "≈ 0.5"),
        ("sin(pi)", "≈ 0"),
        ("tan(45°)", "= 1"),
        ("sin(1 rad)", "≈ 0.8414709848"),
        ("arcsin(0.5)", "= 30°"),
    ]);
    assert_eq!(
        calculate("sin(30)", Notation::Strict, &[]),
        Err(Error::Angle)
    );
    assert_eq!(
        calculate("arcsin(0.5) * 180 / pi", Notation::Strict, &[]),
        Err(Error::AlreadyDegrees)
    );
}

#[test]
fn a_digit_that_is_not_certain_is_never_shown_as_exact() {
    all(&[
        ("ln(1 + 10^-150)", "≈ 0"),
        ("ln(1 + 10^-50)", "≈ 1e-50"),
        ("exp(10^-150)", "≈ 1"),
        ("exp(10^-150) * 10^50", "≈ 1e50"),
        ("sin(pi + 10^-110)", "≈ 0"),
        ("tan(pi/2 + 10^-120)", "! Undefined(TangentOfRightAngle)"),
    ]);
    for text in [
        "round(ln(1 + 10^-150) * 10^150)",
        // Zero, or hardly more, or hardly less: nothing says which.
        "sqrt(sqrt(2)^2 - 2)",
        "ln(sqrt(2)^2 - 2)",
        "(sqrt(2)^2 - 2)^0.3",
        "1 / ln(1 + 10^-150)",
        "round((1 rad / 1 °) * 10^125)",
        "sin((10^120) rad)",
    ] {
        assert_eq!(
            calculate(text, Notation::Strict, &[]),
            Err(Error::Imprecise),
            "{text}"
        );
    }
}

#[test]
fn what_reads_in_two_ways_is_refused() {
    for text in [
        "100 / 5 kg",
        "1 / 2 cup_us → cL",
        "8/2 cup_us",
        "10 / 1/2 h",
        "3 1/2 cup_us",
        "10 km / 1/2 h",
        "8 / 2(2+2)",
        "2pi",
        "4!!",
        "10 % 3",
        "1 25 / 7",
        "1.25.3 / 7",
        "2 m 50",
        "round(2.567,2)",
        "2026-12-25 - 2026-12-24",
        "twenty five * 2",
        "x = 5",
        "11:15 * 2",
        "(11:15)^2",
        "2 h mod 1:00",
        "0x10",
    ] {
        assert!(calculate(text, Notation::Strict, &[]).is_err(), "{text}");
    }
}

#[test]
fn what_mathematics_leave_undefined_says_why() {
    for (text, why) in [
        ("1 / 0", Undefined::DivisionByZero),
        ("(-2)^0.5", Undefined::PowerOfNegative),
        ("sqrt(-1)", Undefined::RootOfNegative),
        ("ln(0)", Undefined::LogarithmOfNegative),
        ("2.5!", Undefined::FactorialOfPart),
        ("arcsin(2)", Undefined::ArcOutOfRange),
        ("tan(90°)", Undefined::TangentOfRightAngle),
        ("sqrt(3 m)", Undefined::PowerOfUnit),
        ("sqrt(2) → /", Undefined::NotAFraction),
    ] {
        let found = calculate(text, Notation::Strict, &[]);
        assert_eq!(found, Err(Error::Undefined(why)), "{text}");
    }
}

#[test]
fn what_would_never_end_is_refused_at_once() {
    let nested = |count: usize| "(".repeat(count) + "1" + &")".repeat(count);
    assert_eq!(shown(&nested(15), Notation::Strict), "= 1");
    let hostile = [
        nested(200),
        "2^".repeat(200) + "2",
        "10% · ".repeat(60) + "5",
        "9^9^9^9".to_owned(),
        "9^-9^9".to_owned(),
        "exp(1e300)".to_owned(),
        "99999999!".to_owned(),
        "1e999999".to_owned(),
        "9".repeat(501),
        vec!["900!"; 60].join("*"),
        vec!["(7^30000 mod 11^900)"; 20].join("*"),
    ];
    let start = std::time::Instant::now();
    for text in hostile {
        assert!(calculate(&text, Notation::Strict, &[]).is_err(), "{text}");
    }
    assert!(start.elapsed() < std::time::Duration::from_secs(5));
}
