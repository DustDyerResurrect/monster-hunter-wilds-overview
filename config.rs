//! monster-hunter-wilds-overview weights table (build 9mqb-8b5b5f).

pub const BUILD: &str = "9mqb-8b5b5f";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 7),
    ("misc", 2),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-9mqb-8b5b5f
