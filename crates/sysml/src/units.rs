//! The units a number may go across in: how the design spells one, what it measures, and the unit of the standard's own
//! library it is written in. A unit the library lacks and that is a plain multiple of one it has goes across in that one,
//! with the design's own words beside it. A unit that is not here goes as text.

/// How the standard's library writes a unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Unit {
    /// What it measures, as `ISQ` names it.
    pub(crate) measures: &'static str,
    /// The unit, with the package it is in.
    unit: &'static str,
    /// What a number in the design's unit is multiplied and divided by.
    times: u64,
    over: u64,
}

const fn as_it_is(measures: &'static str, unit: &'static str) -> Unit {
    scaled(measures, unit, 1, 1)
}

const fn scaled(measures: &'static str, unit: &'static str, times: u64, over: u64) -> Unit {
    Unit {
        measures,
        unit,
        times,
        over,
    }
}

const KNOWN: &[(&[&str], Unit)] = &[
    (&["kg"], as_it_is("mass", "SI::kg")),
    (&["g"], as_it_is("mass", "SI::g")),
    (&["mg"], scaled("mass", "SI::g", 1, 1_000)),
    (&["t", "tonne"], scaled("mass", "SI::kg", 1_000, 1)),
    (&["lb", "lbm"], as_it_is("mass", "USCustomaryUnits::lb")),
    (&["oz"], as_it_is("mass", "USCustomaryUnits::oz")),
    (&["m"], as_it_is("length", "SI::m")),
    (&["mm"], as_it_is("length", "SI::mm")),
    (&["cm"], as_it_is("length", "SI::cm")),
    (&["km"], as_it_is("length", "SI::km")),
    (&["um", "µm"], scaled("length", "SI::mm", 1, 1_000)),
    (&["nm"], scaled("length", "SI::mm", 1, 1_000_000)),
    (&["in"], as_it_is("length", "USCustomaryUnits::'in'")),
    (&["ft"], as_it_is("length", "USCustomaryUnits::ft")),
    (&["yd"], as_it_is("length", "USCustomaryUnits::yd")),
    (&["mi"], as_it_is("length", "USCustomaryUnits::mi")),
    (
        &["s", "sec", "second", "seconds"],
        as_it_is("duration", "SI::s"),
    ),
    (&["ms"], scaled("duration", "SI::s", 1, 1_000)),
    (&["us", "µs"], scaled("duration", "SI::s", 1, 1_000_000)),
    (
        &["min", "minute", "minutes"],
        as_it_is("duration", "SI::min"),
    ),
    (&["h", "hr", "hour", "hours"], as_it_is("duration", "SI::h")),
    (&["d", "day", "days"], as_it_is("duration", "SI::d")),
    (&["A"], as_it_is("electricCurrent", "SI::A")),
    (&["mA"], scaled("electricCurrent", "SI::A", 1, 1_000)),
    (
        &["uA", "µA"],
        scaled("electricCurrent", "SI::A", 1, 1_000_000),
    ),
    (&["V"], as_it_is("electricPotential", "SI::V")),
    (&["mV"], scaled("electricPotential", "SI::V", 1, 1_000)),
    (&["kV"], scaled("electricPotential", "SI::V", 1_000, 1)),
    (&["W"], as_it_is("power", "SI::W")),
    (&["mW"], scaled("power", "SI::W", 1, 1_000)),
    (&["kW"], as_it_is("power", "SI::kW")),
    (&["MW"], scaled("power", "SI::kW", 1_000, 1)),
    (&["hp"], as_it_is("power", "USCustomaryUnits::hp")),
    (&["J"], as_it_is("energy", "SI::J")),
    (&["kJ"], as_it_is("energy", "SI::kJ")),
    (&["MJ"], scaled("energy", "SI::kJ", 1_000, 1)),
    (&["Wh"], as_it_is("energy", "SI::'W⋅h'")),
    (&["kWh"], scaled("energy", "SI::'W⋅h'", 1_000, 1)),
    (&["N"], as_it_is("force", "SI::N")),
    (&["kN"], scaled("force", "SI::N", 1_000, 1)),
    (&["lbf"], as_it_is("force", "USCustomaryUnits::lbf")),
    (&["Pa"], as_it_is("pressure", "SI::Pa")),
    (&["kPa"], scaled("pressure", "SI::Pa", 1_000, 1)),
    (&["MPa"], scaled("pressure", "SI::Pa", 1_000_000, 1)),
    (&["bar"], scaled("pressure", "SI::Pa", 100_000, 1)),
    (&["Hz"], as_it_is("frequency", "SI::Hz")),
    (&["kHz"], scaled("frequency", "SI::Hz", 1_000, 1)),
    (&["MHz"], scaled("frequency", "SI::Hz", 1_000_000, 1)),
    (&["GHz"], scaled("frequency", "SI::Hz", 1_000_000_000, 1)),
    (&["L", "l"], as_it_is("volume", "SI::L")),
    (&["mL", "ml"], scaled("volume", "SI::L", 1, 1_000)),
    (&["m^3", "m³", "m3"], as_it_is("volume", "SI::'m³'")),
    (&["gal"], as_it_is("volume", "USCustomaryUnits::gal")),
    (&["m^2", "m²", "m2"], as_it_is("area", "SI::'m²'")),
    (&["K"], as_it_is("thermodynamicTemperature", "SI::K")),
    (&["rad"], as_it_is("angularMeasure", "SI::rad")),
    (&["deg", "°"], as_it_is("angularMeasure", "SI::'°'")),
    (&["C"], as_it_is("electricCharge", "SI::C")),
    (&["lm"], as_it_is("luminousFlux", "SI::lm")),
    (&["lx"], as_it_is("illuminance", "SI::lx")),
    (&["cd"], as_it_is("luminousIntensity", "SI::cd")),
    (&["N*m", "N⋅m", "Nm"], as_it_is("torque", "SI::'N⋅m'")),
    (&["m/s"], as_it_is("speed", "SI::'m/s'")),
    (&["m/s^2", "m/s²"], as_it_is("acceleration", "SI::'m⋅s⁻²'")),
    (
        &["kg/m^3", "kg/m³"],
        as_it_is("massDensity", "SI::'kg⋅m⁻³'"),
    ),
    (&["ohm", "Ω"], as_it_is("resistance", "SI::'Ω'")),
    (&["F"], as_it_is("capacitance", "SI::F")),
    (&["H"], as_it_is("inductance", "SI::H")),
    (&["T"], as_it_is("magneticFluxDensity", "SI::T")),
    (&["mol"], as_it_is("amountOfSubstance", "SI::mol")),
];

/// The unit a design spells `spelled`, when the standard's library can say it.
pub(crate) fn unit(spelled: &str) -> Option<&'static Unit> {
    let spelled = spelled.trim();
    KNOWN
        .iter()
        .find(|(names, _)| names.contains(&spelled))
        .map(|(_, unit)| unit)
}

impl Unit {
    /// `number` in this unit, as SysML writes a value. None for a number that is none.
    pub(crate) fn value(&self, number: f64) -> Option<String> {
        let number = number * self.times as f64 / self.over as f64;
        number
            .is_finite()
            .then(|| format!("{number} [{}]", self.unit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_goes_across_in_a_unit_the_library_has() {
        let said = |number, spelled| unit(spelled).and_then(|u| u.value(number));
        assert_eq!(said(2.0, "kg").unwrap(), "2 [SI::kg]");
        assert_eq!(said(5.0, " mW ").unwrap(), "0.005 [SI::W]");
        assert_eq!(said(0.1, "kWh").unwrap(), "100 [SI::'W⋅h']");
        assert_eq!(said(-3.5, "in").unwrap(), "-3.5 [USCustomaryUnits::'in']");
        assert_eq!(said(900.0, "USD"), None);
        assert_eq!(said(f64::INFINITY, "kg"), None);
    }

    #[test]
    fn a_spelling_names_one_unit() {
        let mut all: Vec<&str> = KNOWN
            .iter()
            .flat_map(|(names, _)| *names)
            .copied()
            .collect();
        let n = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), n);
    }

    #[test]
    #[ignore = "writes a value in every unit for the standard's own software to read"]
    fn written_out() {
        let folder = std::path::PathBuf::from(std::env::var("SAID").expect("SAID names a folder"));
        let line = |(n, (_, unit)): (usize, &(_, Unit))| {
            let value = unit.value(1.5).unwrap();
            format!("\tattribute 'u{n}' :> ISQ::{} = {value};\n", unit.measures)
        };
        let lines: String = KNOWN.iter().enumerate().map(line).collect();
        std::fs::write(
            folder.join("units.sysml"),
            format!("package 'Units' {{\n{lines}}}\n"),
        )
        .unwrap();
    }
}
