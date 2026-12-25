//! What each way of writing a calculation gives, or why it gives nothing.

use calculette::{Error, Notation, calculate};

/// `text`, worked out, as it is shown.
fn shown(text: &str, notation: Notation) -> String {
    calculate(text, notation).map_or_else(|error| format!("! {error}"), |answer| answer.to_string())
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
        ("882.03 / 6 to 3 dp", "= 147.005"),
        ("round(882.03 / 6; 2)", "= 147.01"),
        ("10.0085 to 3 dp", "= 10.009"),
        ("1/3", "≈ 0.3333333333"),
        ("0.99999999999999", "≈ 1"),
        ("0,375 en fraction", "= 3/8"),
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
        ("3 fois 4 plus 2", "= 14"),
        ("15 divisé par 4", "= 3.75"),
        ("7 x 8", "= 56"),
        ("√16", "= 4"),
        ("square root of 16", "= 4"),
        ("racine carrée de 16", "= 4"),
        ("square(3)", "! unknown word: square"),
        ("asin(1)", "= 90°"),
        // Rounded angles are wrong here, by a known amount.
        ("sin(10^22 * 1 rad)", "≈ -0.8522008498"),
        ("tan(355/226 * 1 rad)", "≈ -7497258.1853255871"),
        ("(1 - cos(10^-20 * 1 rad)) * 10^40", "≈ 0.5"),
        ("asin(-1)", "= -90°"),
        ("acos(-1)", "= 180°"),
        ("acos(1)", "= 0°"),
        ("acos(1 - 10^-150)", "≈ 0°"),
        ("atan(-1)", "= -45°"),
        ("asin(sqrt(2) * sqrt(2) / 2)", "≈ 90°"),
        ("exp(500)", "≈ 1.403592218e217"),
        ("log(1000)", "= 3"),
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
            matches!(calculate(text, Notation::Strict), Err(Error::Ambiguous(..))),
            "{text}"
        );
        assert_eq!(shown(text, Notation::Point), point);
        assert_eq!(shown(text, Notation::Comma), comma);
    }
    // One number of the calculation contradicts the notation.
    let mixed = calculate("1.250.000 + 897.000", Notation::Point);
    assert!(matches!(mixed, Err(Error::Ambiguous(..))));
    assert_eq!(shown("1.250.000 + 897.000", Notation::Comma), "= 2147000");
}

#[test]
fn percentages_read_as_people_mean_them() {
    all(&[
        ("17 % de 2349", "= 399.33"),
        ("17% * 2349", "= 399.33"),
        ("2349,90 € + 20 %", "= 2819.88 €"),
        ("2349 - 35 %", "= 1526.85"),
        ("10% + 5%", "= 15 %"),
        ("100 / 10% of 355", "≈ 2.8169014085"),
        ("1/4 to %", "= 25 %"),
        ("1/3 to % to 2 dp", "= 33.33 %"),
        ("round(12.5%)", "= 13 %"),
        ("floor(99.9%)", "= 99 %"),
        ("12.3456% to 2 dp", "= 12.35 %"),
    ]);
}

#[test]
fn units_are_carried_and_checked() {
    all(&[
        ("437 km / 5 heures", "= 87.4 km/h"),
        ("3 h 45 min * 2", "= 7.5 h"),
        ("3h45 * 2", "= 7.5 h"),
        ("3 feet 5 inches to cm", "= 104.14 cm"),
        ("5 in in cm", "= 12.7 cm"),
        ("3 livres en kg", "= 1.36077711 kg"),
        ("0.5 tasse en cl", "= 11.829411825 cL"),
        ("1/2 cup to cl", "= 11.829411825 cL"),
        ("3 * 3/4 h", "= 2.25 h"),
        ("-1/2 km/h", "= -0.5 km/h"),
        ("1/2e1 + 1", "= 1.05"),
        ("6.5 L / 100 km * 420 km", "= 27.3 L"),
        ("50 €/h * 35 h", "= 1750 €"),
        ("5 mW to W", "= 0.005 W"),
        ("5 MW to W", "= 5000000 W"),
        ("6 m / 2 s^-1", "= 3 m·s"),
        ("5 kg + 3 m", "! kg and m do not measure the same thing"),
        ("100 USD to EUR", "! there is no exchange rate here"),
    ]);
}

#[test]
fn a_word_that_names_two_things_is_never_guessed() {
    all(&[
        ("5 mille euros", "= 5000 €"),
        ("2,5 millions * 2", "= 5000000"),
        ("1 milliard / 4", "= 250000000"),
        ("2 US cups to ml", "= 473.176473 mL"),
        ("5 KB to B", "= 5000 B"),
        ("2000 kcal to kJ", "= 8368 kJ"),
        ("2 kilocalories to J", "= 8368 J"),
        ("10 N·m to J", "= 10 J"),
        ("50 J to N·m", "= 50 N·m"),
    ]);
    for text in [
        "2000 calories to kJ",
        "3 pintes en litres",
        "3 milles en km",
        "100 francs * 2",
        "3 tons to kg",
        "2 billion * 2",
    ] {
        let found = calculate(text, Notation::Strict);
        assert!(
            matches!(found, Err(Error::Ambiguous(..))),
            "{text}: {found:?}"
        );
    }
    for text in [
        "3 livres sterling",
        "60 dB + 60 dB",
        "50 ct",
        "5K€ * 2",
        "2 G",
        "5 NM to km",
        "10 N m to J",
        "5 Mb to B",
    ] {
        assert!(calculate(text, Notation::Strict).is_err(), "{text}");
    }
}

#[test]
fn temperatures_are_readings_or_differences_never_both() {
    all(&[
        ("20 °C to °F", "= 68 °F"),
        ("20 degrees Celsius to Fahrenheit", "= 68 °F"),
        ("300 K to °C", "= 26.85 °C"),
        ("-273.15 °C to K", "= 0 K"),
        ("0 K to °F", "= -459.67 °F"),
        (
            "-300 °C to K",
            "! it has no result: it is below the absolute zero",
        ),
        ("20 °C - 5 °C", "= 15 °C"),
    ]);
    for text in [
        "20 °C - 5 °C to °F",
        "20 °C * 2",
        "20 °C + 5 °F",
        "20 °C + 10 %",
        "(20 °C)^2",
        "20 °C mod 7 °C",
    ] {
        assert_eq!(
            calculate(text, Notation::Strict),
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
        ("8:40 + 11:15", "! unexpected time of day"),
        ("-8:40", "! unexpected time of day"),
        ("8:40 + 10 %", "! unexpected time of day"),
        ("8:40 to 1 dp", "! unexpected time of day"),
        ("8:40 + 100 km / (70 km/h)", "≈ 10:05:43"),
        ("11:15 - 8:40 to min", "= 155 min"),
        ("11:15 - 8:40 to 2 dp", "= 2.58 h"),
    ]);
}

#[test]
fn a_time_may_pass_midnight_and_says_the_day() {
    all(&[
        ("23:40 + 8 h", "= 7:40 (+1 day)"),
        ("23:59:30 + 45 s", "= 0:00:15 (+1 day)"),
        ("7:15 - 8 h", "= 23:15 (-1 day)"),
        ("8:00 + 50 h", "= 10:00 (+2 days)"),
        ("20:00 + 4 h", "= 0:00 (+1 day)"),
        ("(23:40 + 8 h) - 23:40", "= 8 h"),
        (
            "(23:40 + 8 h) to min",
            "! it has no result: it passes midnight",
        ),
    ]);
}

#[test]
fn from_a_time_to_another() {
    all(&[
        ("23:40 to 7:15", "= 7 h 35 min"),
        ("de 23h40 à 7h15", "= 7 h 35 min"),
        ("from 11:40 pm to 7:15 am", "= 7 h 35 min"),
        ("8:40 to 11:15", "= 2 h 35 min"),
        ("8 h à 17 h 30", "= 9 h 30 min"),
        ("20:00 to midnight", "= 4 h"),
        ("20 h to 24 h", "= 4 h"),
        ("midi à 13h30", "= 1 h 30 min"),
        ("12 am to 12 pm", "= 12 h"),
        ("23:40 -> 7:15 to min", "= 455 min"),
        ("(8:40 + 1 h) to 11:00", "= 1 h 20 min"),
        ("(23:40 to 7:15) * 5", "= 37 h 55 min"),
        ("9h30 to 12h + 14h to 18h", "= 6 h 30 min"),
        ("8:00 to 12:00 - 15 min", "= 3 h 45 min"),
        ("(22:00 to 6:00) * 12 €/h", "= 96 €"),
        // No time ends these: they are conversions.
        ("3h45 to min", "= 225 min"),
        ("8:40 to min", "= 520 min"),
        ("3h20 to 2 dp", "= 3.33 h"),
    ]);
}

#[test]
fn times_that_read_in_two_ways_say_how_to_write_them() {
    all(&[
        (
            "7:15 - 23:40",
            "! it reads in two ways: write 23:40 to 7:15 or 7:15 to 23:40",
        ),
        (
            "7h15 - 23h40",
            "! it reads in two ways: write 23:40 to 7:15 or -(23:40 - 7:15)",
        ),
        ("-(23:40 - 7:15)", "≈ -16.4166666667 h"),
        ("48 h - 50 h", "= -2 h"),
        ("8:00 to 8:00", "! it reads in two ways: write 0 h or 24 h"),
        (
            "8:40 + 1 h to 11:00",
            "! it reads in two ways: write (… + …) to … or … + (… to …)",
        ),
    ]);
    for text in [
        "13 pm + 1 h",
        "0:30 am + 1 h",
        "24:30 + 1 h",
        "from 5 kg",
        "2 * 8 h to 12 h",
        "8 h to 12 h * 2",
    ] {
        assert!(calculate(text, Notation::Strict).is_err(), "{text}");
    }
}

#[test]
fn an_angle_says_its_unit() {
    all(&[
        ("sin(30°)", "= 0.5"),
        ("sin(pi/6)", "≈ 0.5"),
        ("sin(pi)", "≈ 0"),
        ("tan(45 degrés)", "= 1"),
        ("sin(1 rad)", "≈ 0.8414709848"),
        ("asin(0.5)", "= 30°"),
    ]);
    assert_eq!(calculate("sin(30)", Notation::Strict), Err(Error::Angle));
    assert_eq!(
        calculate("asin(0.5) * 180 / pi", Notation::Strict),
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
        (
            "tan(pi/2 + 10^-120)",
            "! it has no result: the tangent of 90°",
        ),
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
            calculate(text, Notation::Strict),
            Err(Error::Imprecise),
            "{text}"
        );
    }
}

#[test]
fn what_reads_in_two_ways_is_refused() {
    for text in [
        "100 / 5 kg",
        "1 / 2 cup to cl",
        "8/2 cups",
        "10 / 1/2 h",
        "3 1/2 cups",
        "10 km / 1/2 hour",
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
        assert!(calculate(text, Notation::Strict).is_err(), "{text}");
    }
}

#[test]
fn what_would_never_end_is_refused_at_once() {
    let nested = |count: usize| "(".repeat(count) + "1" + &")".repeat(count);
    assert_eq!(shown(&nested(15), Notation::Strict), "= 1");
    let hostile = [
        nested(200),
        "2^".repeat(200) + "2",
        "10% of ".repeat(60) + "5",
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
        assert!(calculate(&text, Notation::Strict).is_err(), "{text}");
    }
    assert!(start.elapsed() < std::time::Duration::from_secs(5));
}
