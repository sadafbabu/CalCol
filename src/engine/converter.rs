#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitCategory {
    Length,
    Mass,
    Temperature,
    Data,
    Speed,
    Time,
    Area,
}

impl UnitCategory {
    pub const ALL: [UnitCategory; 7] = [
        UnitCategory::Length,
        UnitCategory::Mass,
        UnitCategory::Temperature,
        UnitCategory::Data,
        UnitCategory::Speed,
        UnitCategory::Time,
        UnitCategory::Area,
    ];

    pub fn label(self) -> &'static str {
        match self {
            UnitCategory::Length => "Length",
            UnitCategory::Mass => "Mass",
            UnitCategory::Temperature => "Temp",
            UnitCategory::Data => "Data",
            UnitCategory::Speed => "Speed",
            UnitCategory::Time => "Time",
            UnitCategory::Area => "Area",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitDef {
    pub id: &'static str,
    pub symbol: &'static str,
    pub name: &'static str,
    /// Multiplicative factor to SI/base unit (unused for Temperature).
    pub factor: f64,
}

pub fn units_for(cat: UnitCategory) -> &'static [UnitDef] {
    match cat {
        UnitCategory::Length => &[
            UnitDef {
                id: "mm",
                symbol: "mm",
                name: "Millimeter",
                factor: 0.001,
            },
            UnitDef {
                id: "cm",
                symbol: "cm",
                name: "Centimeter",
                factor: 0.01,
            },
            UnitDef {
                id: "m",
                symbol: "m",
                name: "Meter",
                factor: 1.0,
            },
            UnitDef {
                id: "km",
                symbol: "km",
                name: "Kilometer",
                factor: 1000.0,
            },
            UnitDef {
                id: "in",
                symbol: "in",
                name: "Inch",
                factor: 0.0254,
            },
            UnitDef {
                id: "ft",
                symbol: "ft",
                name: "Foot",
                factor: 0.3048,
            },
            UnitDef {
                id: "yd",
                symbol: "yd",
                name: "Yard",
                factor: 0.9144,
            },
            UnitDef {
                id: "mi",
                symbol: "mi",
                name: "Mile",
                factor: 1609.344,
            },
        ],
        UnitCategory::Mass => &[
            UnitDef {
                id: "mg",
                symbol: "mg",
                name: "Milligram",
                factor: 0.000001,
            },
            UnitDef {
                id: "g",
                symbol: "g",
                name: "Gram",
                factor: 0.001,
            },
            UnitDef {
                id: "kg",
                symbol: "kg",
                name: "Kilogram",
                factor: 1.0,
            },
            UnitDef {
                id: "t",
                symbol: "t",
                name: "Metric Ton",
                factor: 1000.0,
            },
            UnitDef {
                id: "oz",
                symbol: "oz",
                name: "Ounce",
                factor: 0.028349523125,
            },
            UnitDef {
                id: "lb",
                symbol: "lb",
                name: "Pound",
                factor: 0.45359237,
            },
        ],
        UnitCategory::Temperature => &[
            UnitDef {
                id: "c",
                symbol: "°C",
                name: "Celsius",
                factor: 1.0,
            },
            UnitDef {
                id: "f",
                symbol: "°F",
                name: "Fahrenheit",
                factor: 1.0,
            },
            UnitDef {
                id: "k",
                symbol: "K",
                name: "Kelvin",
                factor: 1.0,
            },
        ],
        UnitCategory::Data => &[
            UnitDef {
                id: "b",
                symbol: "B",
                name: "Byte",
                factor: 1.0,
            },
            UnitDef {
                id: "kb",
                symbol: "KB",
                name: "Kilobyte (10³)",
                factor: 1_000.0,
            },
            UnitDef {
                id: "mb",
                symbol: "MB",
                name: "Megabyte (10⁶)",
                factor: 1_000_000.0,
            },
            UnitDef {
                id: "gb",
                symbol: "GB",
                name: "Gigabyte (10⁹)",
                factor: 1_000_000_000.0,
            },
            UnitDef {
                id: "tb",
                symbol: "TB",
                name: "Terabyte (10¹²)",
                factor: 1_000_000_000_000.0,
            },
            UnitDef {
                id: "kib",
                symbol: "KiB",
                name: "Kibibyte (2¹⁰)",
                factor: 1_024.0,
            },
            UnitDef {
                id: "mib",
                symbol: "MiB",
                name: "Mebibyte (2²⁰)",
                factor: 1_048_576.0,
            },
            UnitDef {
                id: "gib",
                symbol: "GiB",
                name: "Gibibyte (2³⁰)",
                factor: 1_073_741_824.0,
            },
        ],
        UnitCategory::Speed => &[
            UnitDef {
                id: "mps",
                symbol: "m/s",
                name: "Meters / sec",
                factor: 1.0,
            },
            UnitDef {
                id: "kmh",
                symbol: "km/h",
                name: "Kilometers / hr",
                factor: 1.0 / 3.6,
            },
            UnitDef {
                id: "mph",
                symbol: "mph",
                name: "Miles / hr",
                factor: 0.44704,
            },
            UnitDef {
                id: "kn",
                symbol: "kn",
                name: "Knots",
                factor: 0.5144444444,
            },
        ],
        UnitCategory::Time => &[
            UnitDef {
                id: "ms",
                symbol: "ms",
                name: "Millisecond",
                factor: 0.001,
            },
            UnitDef {
                id: "s",
                symbol: "s",
                name: "Second",
                factor: 1.0,
            },
            UnitDef {
                id: "min",
                symbol: "min",
                name: "Minute",
                factor: 60.0,
            },
            UnitDef {
                id: "hr",
                symbol: "hr",
                name: "Hour",
                factor: 3600.0,
            },
            UnitDef {
                id: "day",
                symbol: "d",
                name: "Day",
                factor: 86_400.0,
            },
            UnitDef {
                id: "wk",
                symbol: "wk",
                name: "Week",
                factor: 604_800.0,
            },
        ],
        UnitCategory::Area => &[
            UnitDef {
                id: "cm2",
                symbol: "cm²",
                name: "Square cm",
                factor: 0.0001,
            },
            UnitDef {
                id: "m2",
                symbol: "m²",
                name: "Square meter",
                factor: 1.0,
            },
            UnitDef {
                id: "km2",
                symbol: "km²",
                name: "Square km",
                factor: 1_000_000.0,
            },
            UnitDef {
                id: "ha",
                symbol: "ha",
                name: "Hectare",
                factor: 10_000.0,
            },
            UnitDef {
                id: "ft2",
                symbol: "ft²",
                name: "Square foot",
                factor: 0.09290304,
            },
            UnitDef {
                id: "acre",
                symbol: "ac",
                name: "Acre",
                factor: 4046.8564224,
            },
        ],
    }
}

pub fn convert(cat: UnitCategory, value: f64, from_id: &str, to_id: &str) -> Option<f64> {
    if !value.is_finite() {
        return None;
    }
    if cat == UnitCategory::Temperature {
        let celsius = match from_id {
            "c" => value,
            "f" => (value - 32.0) * (5.0 / 9.0),
            "k" => value - 273.15,
            _ => return None,
        };
        let target = match to_id {
            "c" => celsius,
            "f" => celsius * (9.0 / 5.0) + 32.0,
            "k" => celsius + 273.15,
            _ => return None,
        };
        return target.is_finite().then_some(target);
    }

    let list = units_for(cat);
    let from = list.iter().find(|u| u.id == from_id)?;
    let to = list.iter().find(|u| u.id == to_id)?;
    let result = value * (from.factor / to.factor);
    result.is_finite().then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::parser::format_number;

    #[test]
    fn converts_length_accurately() {
        let km_to_m = convert(UnitCategory::Length, 2.5, "km", "m").unwrap();
        assert_eq!(format_number(km_to_m), "2500");

        let ft_to_in = convert(UnitCategory::Length, 1.0, "ft", "in").unwrap();
        assert_eq!(format_number(ft_to_in), "12");
    }

    #[test]
    fn converts_temperatures_accurately() {
        let c_to_f = convert(UnitCategory::Temperature, 100.0, "c", "f").unwrap();
        assert_eq!(format_number(c_to_f), "212");

        let f_to_c = convert(UnitCategory::Temperature, 32.0, "f", "c").unwrap();
        assert_eq!(format_number(f_to_c), "0");

        let c_to_k = convert(UnitCategory::Temperature, 0.0, "c", "k").unwrap();
        assert_eq!(format_number(c_to_k), "273.15");
    }

    #[test]
    fn converts_binary_data_units() {
        let gib_to_mib = convert(UnitCategory::Data, 2.0, "gib", "mib").unwrap();
        assert_eq!(format_number(gib_to_mib), "2048");
    }
    #[test]
    fn avoids_intermediate_overflow_and_rejects_nonfinite_results() {
        assert_eq!(
            convert(UnitCategory::Length, f64::MAX, "km", "km"),
            Some(f64::MAX)
        );
        assert!(convert(UnitCategory::Length, f64::MAX, "km", "m").is_none());
        assert!(convert(UnitCategory::Temperature, f64::MAX, "c", "f").is_none());
    }
}
