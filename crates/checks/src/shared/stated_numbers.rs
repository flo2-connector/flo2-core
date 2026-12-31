//! The numbers with a unit a text states: which they are, and in what unit. A reading of words, and nothing of a design.
//!
//! Told apart from what needs no origin: a date, a version, an id, a count ("3 parts"), a share in per cent, a size in
//! bytes, a span of days or more, and a figure quoted from somebody. What is left is a quantity somebody measured, worked
//! out or was told: a length, a weight, a time, a current, a price. The units are listed here, since a word such as "in" or
//! "a" after a number is no unit in a sentence, and no calculator can say so.

/// A number with its unit, as a text states it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Stated {
    /// Its number and unit, the unit in its one spelling: "5200 mAh".
    pub said: String,
    pub value: f64,
    pub unit: &'static str,
    /// How many places after the point it is given to.
    places: usize,
}

impl Stated {
    /// Whether `source` is where it came from: the same unit, and the same number to the places it is stated to.
    pub(crate) fn is_from(&self, source: &Stated) -> bool {
        let places = i32::try_from(self.places).unwrap_or(i32::MAX);
        let half = 0.5 * 10f64.powi(-places);
        self.unit == source.unit
            && (self.value - source.value).abs() <= half * (1.0 + 1e-9) + self.value.abs() * 1e-12
    }
}

/// Each unit in its one spelling, and the others it is written in.
const UNITS: &[(&str, &[&str])] = &[
    ("mg", &["milligrams", "milligram"]),
    ("g", &["grams", "gram"]),
    ("kg", &["kilograms", "kilogram", "kilos", "kilo"]),
    ("t", &["tonnes", "tonne"]),
    ("lb", &["lbs", "pounds", "pound"]),
    ("oz", &["ounces", "ounce"]),
    ("µm", &["um", "microns", "micron"]),
    (
        "mm",
        &["millimetres", "millimeters", "millimetre", "millimeter"],
    ),
    (
        "cm",
        &["centimetres", "centimeters", "centimetre", "centimeter"],
    ),
    ("m", &["metres", "meters", "metre", "meter"]),
    (
        "km",
        &["kilometres", "kilometers", "kilometre", "kilometer"],
    ),
    ("inch", &["inches"]),
    ("ft", &["feet", "foot"]),
    ("yd", &["yards", "yard"]),
    ("mile", &["miles"]),
    ("mm²", &["mm2", "mm^2"]),
    ("cm²", &["cm2", "cm^2"]),
    ("m²", &["m2", "m^2", "square metres", "square meters"]),
    ("ft²", &["ft2", "ft^2", "sq ft", "square feet"]),
    ("cm³", &["cm3", "cm^3"]),
    ("m³", &["m3", "m^3", "cubic metres", "cubic meters"]),
    ("ft³", &["ft3", "ft^3", "cu ft", "cubic feet"]),
    ("ml", &["mL", "millilitres", "milliliters"]),
    ("l", &["L", "litres", "liters", "litre", "liter"]),
    ("gallon", &["gallons", "gal"]),
    ("ns", &["nanoseconds"]),
    ("µs", &["us", "microseconds"]),
    ("ms", &["milliseconds", "millisecond"]),
    ("s", &["sec", "seconds", "second"]),
    ("min", &["minutes", "minute", "mins"]),
    ("h", &["hours", "hour", "hrs", "hr"]),
    ("m/s", &[]),
    ("km/h", &["kph"]),
    ("mph", &[]),
    ("m/s²", &["m/s2", "m/s^2"]),
    ("rpm", &[]),
    ("Hz", &["hertz"]),
    ("kHz", &[]),
    ("MHz", &[]),
    ("GHz", &[]),
    ("mV", &[]),
    ("V", &["volts", "volt"]),
    ("kV", &[]),
    ("mA", &[]),
    ("A", &["amps", "amp", "amperes"]),
    ("mAh", &[]),
    ("Ah", &[]),
    ("mW", &[]),
    ("W", &["watts", "watt"]),
    ("kW", &["kilowatts", "kilowatt"]),
    ("MW", &[]),
    ("Wh", &[]),
    ("kWh", &[]),
    ("MWh", &[]),
    ("J", &["joules", "joule"]),
    ("kJ", &[]),
    ("MJ", &[]),
    ("kcal", &["calories"]),
    ("BTU", &["Btu"]),
    ("therm", &["therms"]),
    ("Ω", &["ohm", "ohms"]),
    ("kΩ", &["kohm"]),
    ("dB", &["dBA", "decibels"]),
    ("Pa", &["pascals"]),
    ("kPa", &[]),
    ("MPa", &[]),
    ("GPa", &[]),
    ("bar", &[]),
    ("psi", &[]),
    ("psf", &["lb/ft²", "lb/ft2", "lb/ft^2"]),
    ("N", &["newtons", "newton"]),
    ("kN", &[]),
    ("Nm", &["N·m", "N*m", "newton metres", "newton meters"]),
    ("lbf", &[]),
    ("kg/m³", &["kg/m3", "kg/m^3"]),
    ("g/cm³", &["g/cm3", "g/cm^3"]),
    ("°C", &["degC"]),
    ("°F", &["degF"]),
    ("°", &["degrees", "degree"]),
    ("lm", &["lumens"]),
    ("lx", &["lux"]),
];

/// The signs of money, each its own unit.
const MONEY: &[(char, &str)] = &[('$', "$"), ('€', "€"), ('£', "£")];

/// The numbers with a unit `text` states, in order. With `but_quoted`, what stands between quotation marks is passed over.
pub(crate) fn stated(text: &str, but_quoted: bool) -> Vec<Stated> {
    let c: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if but_quoted && let Some(end) = quoted_to(&c, i) {
            i = end + 1;
            continue;
        }
        if !c[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let end = number_end(&c, i);
        if belongs_to_more(&c, i, end) {
            // A date, a version, an id: the whole of it is passed over.
            i = end;
            while i < c.len() && (c[i].is_alphanumeric() || "-._:/".contains(c[i])) {
                i += 1;
            }
            continue;
        }
        let digits: String = c[i..end].iter().filter(|x| **x != ',').collect();
        let places = digits.split_once('.').map_or(0, |(_, after)| after.len());
        if let (Ok(value), Some((unit, after))) =
            (digits.parse::<f64>(), unit_of(&c, i, end, &digits))
        {
            let minus = i > 0 && matches!(c[i - 1], '-' | '−');
            let value = if minus { -value } else { value };
            found.push(Stated {
                said: said(value, places, unit),
                value,
                unit,
                places,
            });
            i = after;
        } else {
            i = end;
        }
    }
    found
}

/// A number and its unit in the one way they are said here.
fn said(value: f64, places: usize, unit: &str) -> String {
    if MONEY.iter().any(|(_, m)| *m == unit) {
        format!("{unit}{value:.places$}")
    } else {
        format!("{value:.places$} {unit}")
    }
}

/// Where the quotation that opens at `i` ends; none where none opens, or where it is never closed.
fn quoted_to(c: &[char], i: usize) -> Option<usize> {
    let close = match c[i] {
        // After a digit it is the mark for inches.
        '"' if i == 0 || !c[i - 1].is_ascii_digit() => '"',
        '“' => '”',
        '`' => '`',
        _ => return None,
    };
    (i + 1..c.len()).find(|at| c[*at] == close)
}

/// Where the number that begins at `i` ends: its digits, a comma before three more, a point before one more.
fn number_end(c: &[char], i: usize) -> usize {
    let digit = |at: usize| c.get(at).is_some_and(char::is_ascii_digit);
    let mut at = i;
    let mut point = false;
    loop {
        if digit(at) {
            at += 1;
        } else if c.get(at) == Some(&',')
            && !point
            && (1..=3).all(|n| digit(at + n))
            && !digit(at + 4)
        {
            at += 4;
        } else if c.get(at) == Some(&'.') && !point && digit(at + 1) {
            point = true;
            at += 1;
        } else {
            return at;
        }
    }
}

/// Whether the digits from `i` to `end` are a piece of something longer: a date, a version, a name.
fn belongs_to_more(c: &[char], i: usize, end: usize) -> bool {
    let before = |n: usize| i.checked_sub(n).map(|at| c[at]);
    let glued = match before(1) {
        Some('-' | '−') => before(2).is_some_and(|x| !x.is_whitespace() && x != '('),
        Some(x) => x.is_alphanumeric() || ".:/#_".contains(x),
        None => false,
    };
    let goes_on = c.get(end).is_some_and(|x| "-.:/".contains(*x))
        && c.get(end + 1).is_some_and(char::is_ascii_digit);
    glued || goes_on
}

/// The unit of the number from `i` to `end`, and where it ends in the text.
fn unit_of(c: &[char], i: usize, end: usize, digits: &str) -> Option<(&'static str, usize)> {
    if let Some((_, money)) = MONEY.iter().find(|(sign, _)| i > 0 && c[i - 1] == *sign) {
        // "$2M" and "$2k" are not the number they begin with, so they are left to a person's reading.
        let more = c.get(end).is_some_and(|x| x.is_alphabetic());
        return (!more).then_some((*money, end));
    }
    let apart = c
        .get(end)
        .is_some_and(|x| matches!(x, ' ' | '\u{a0}' | '-'));
    let from = end + usize::from(apart);
    let rest = &c[from.min(c.len())..];
    let mut best: Option<(&'static str, usize)> = None;
    for (unit, others) in UNITS {
        for spelling in std::iter::once(unit).chain(others.iter()) {
            let length = spelling.chars().count();
            let is_it = rest.len() >= length
                && spelling.chars().zip(rest).all(|(a, b)| a == *b)
                && !rest
                    .get(length)
                    .is_some_and(|x| x.is_alphanumeric() || "_/^²³°·".contains(*x));
            if is_it && best.is_none_or(|(_, longest)| length > longest) {
                best = Some((*unit, length));
            }
        }
    }
    let (unit, length) = best?;
    // "The 1990s" is no time in seconds.
    let a_decade = unit == "s" && !apart && digits.len() == 4 && digits.ends_with('0');
    (!a_decade).then_some((unit, from + length))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn says(text: &str) -> Vec<String> {
        stated(text, true).into_iter().map(|s| s.said).collect()
    }

    #[test]
    fn a_quantity_is_read_however_it_is_written() {
        assert_eq!(
            says("It holds 5,200 mAh and draws 18 A."),
            ["5200 mAh", "18 A"]
        );
        assert_eq!(
            says("a 12-foot span, 280 sq ft in all"),
            ["12 ft", "280 ft²"]
        );
        assert_eq!(
            says("wait 1.50 seconds, or 40-second steps"),
            ["1.50 s", "40 s"]
        );
        assert_eq!(
            says("at -5 °C, 3m/s, (0.25 kg/m^3)"),
            ["-5 °C", "3 m/s", "0.25 kg/m³"]
        );
        assert_eq!(says("It may cost $1,250 or €70."), ["$1250", "€70"]);
    }

    #[test]
    fn what_needs_no_origin_is_passed_over() {
        for text in [
            "On 2026-12-27 at 14:05 it was 3 of 4 parts, in 2 a day.",
            "Version 1.2.3 of reading-12 s, PR 232, #15 m, v2 g",
            "About 12% or 300 MB, for 9 days",
            "The owner said \"no more than 5 kg\", and `wait 3 s` is the command.",
            "In the 1990s, 5 in the first row and 3 at the end; 3 sets, 4 more",
            "Between 5-10 m",
        ] {
            assert!(says(text).is_empty(), "{text}: {:?}", says(text));
        }
        assert_eq!(stated("\"value\":\"152 g\"", false)[0].said, "152 g");
    }

    #[test]
    fn a_number_is_from_one_that_gives_it_to_the_places_it_is_stated_to() {
        let one = |text: &str| stated(text, false).remove(0);
        assert!(one("17.3 min").is_from(&one("17.333333 min")));
        assert!(one("17 minutes").is_from(&one("17.3 min")));
        assert!(!one("17.4 min").is_from(&one("17.333333 min")));
        assert!(!one("17.3 min").is_from(&one("17.3 h")));
        assert!(one("$70").is_from(&one("$70.00")));
    }
}
