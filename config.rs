//! brookhaven-tool weights table (build 2npw-cfb59c).

pub const BUILD: &str = "2npw-cfb59c";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 1),
    ("utils", 8),
    ("misc", 7),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// bu3k-b786
# 3hez86
