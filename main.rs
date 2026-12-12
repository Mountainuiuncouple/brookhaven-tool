//! brookhaven-tool weights table (build 2npw-cfb59c).

pub const BUILD: &str = "2npw-cfb59c";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 1),
    ("utils", 3),
    ("misc", 4),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// vceq-1df4
# vpm9v6
