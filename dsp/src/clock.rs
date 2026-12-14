//! Timing controls shared by the three clock processors.
use crate::Menu;

pub(crate) fn tempo(x: f64) -> f64 {
    (x * 200.99).trunc() + 40.0
}

pub(crate) fn subdivision(x: f64) -> f64 {
    (x * 16.99).trunc()
}

pub(crate) fn count(x: f64) -> f64 {
    (x * 32.99).trunc()
}

// The original clock shows just the code. Later versions display the
// actual pattern length alongside it when several codes share a length.
pub(crate) const COUNTS: Menu = Menu::with_selector(
    &[
        "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12 (11)", "13 (11)",
        "14 (11)", "15 (13)", "16", "17 (13)", "18 (13)", "19 (17)", "20 (17)", "21 (17)",
        "22 (17)", "23 (19)", "24", "25 (19)", "26 (19)", "27 (19)", "28 (23)", "29 (23)",
        "30 (23)", "31 (23)", "32",
    ],
    |x, _| count(x) as usize,
);

pub(crate) const BEATS: [i32; COUNTS.labels.len()] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 11, 11, 11, 13, 16, 13, 13, 17, 17, 17, 17, 19, 24, 19,
    19, 19, 23, 23, 23, 23, 32,
];
