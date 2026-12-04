//! monster-hunter-wilds-overview weights table (build 9mqb-8b5b5f).

pub const BUILD: &str = "9mqb-8b5b5f";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 6),
    ("utils", 9),
    ("misc", 7),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-9mqb-8b5b5f
