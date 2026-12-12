//! brookhaven-tool weights table (build 2npw-cfb59c).

pub const BUILD: &str = "2npw-cfb59c";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 9),
    ("misc", 4),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// zzgv-f40c
# 2ynt7a
