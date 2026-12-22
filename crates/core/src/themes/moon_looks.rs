//! The themes the looks ([`crate::looks`]) are made with. One row each: id, name, ground, words, cursor, the 8 colors, the 8
//! bright ones.

use super::{BuiltinTheme, Rgb8, ThemeColors};

type Row = (&'static str, &'static str, [u32; 3], [u32; 8], [u32; 8]);

const ROWS: [Row; 11] = [
    ("moon-dusk", "Moon Dusk", [0x1A1326, 0xF0E4FA, 0xFF7AC6],
        [0x120C1C, 0xFF6F9C, 0x7FE3B8, 0xFFC27A, 0x86A8FF, 0xC98BFF, 0x6FD8E8, 0xE6DAF2], [0x8D7EA6, 0xFF94B6, 0xA2F0CF, 0xFFD79F, 0xAAC2FF, 0xDBB0FF, 0x9AE8F3, 0xFFF8FF]),
    ("moon-tape", "Moon Tape", [0x0E1A4A, 0xF2F5FF, 0xFFFFFF],
        [0x091235, 0xFF8A94, 0x8CEBB4, 0xFFE08A, 0x9DB8FF, 0xDDA6FF, 0x8CE6FF, 0xDDE4FF], [0x8E9CD6, 0xFFAAB1, 0xB0F5CC, 0xFFEBAF, 0xBFD0FF, 0xEAC6FF, 0xB3F0FF, 0xFFFFFF]),
    ("moon-amber", "Moon Amber", [0x17100A, 0xFFC36B, 0xFFE0A8],
        [0x0E0905, 0xFF7E5C, 0xC9C76A, 0xFFB03B, 0xD9A777, 0xF09A72, 0xE0BD84, 0xF2D3A0], [0x967A56, 0xFF9E82, 0xDEDC8E, 0xFFC76E, 0xE8C09A, 0xF7B696, 0xEFD3A6, 0xFFF0D6]),
    ("moon-phosphor", "Moon Phosphor", [0x0A140E, 0x9BF5B4, 0xD2FFDC],
        [0x060D09, 0xF28D7C, 0x5FE08A, 0xD6DB72, 0x74C6B0, 0xA9D49A, 0x6EE5C4, 0xC4EFCF], [0x64896F, 0xF8AB9D, 0x8AF0AB, 0xE5E99A, 0x9ADBC9, 0xC4E5B9, 0x9BF2DA, 0xEBFFF0]),
    ("moon-grid", "Moon Grid", [0x150F2E, 0xE9E2FF, 0xFF5FC8],
        [0x0D0920, 0xFF6591, 0x6BECC0, 0xFFCB6B, 0x7E9BFF, 0xE07BFF, 0x4FE1FF, 0xDCD3F7], [0x8478B8, 0xFF8DAE, 0x95F5D4, 0xFFDC98, 0xA5B9FF, 0xEBA3FF, 0x87EBFF, 0xFFFFFF]),
    ("moon-sunset", "Moon Sunset", [0x20131F, 0xFFE9DE, 0xFFB26B],
        [0x160C15, 0xFF7A70, 0xA9DB93, 0xFFC46B, 0x9FAEF2, 0xEE8FC4, 0x86D3D6, 0xF2D9CF], [0xA07E90, 0xFF9C94, 0xC2E9B1, 0xFFD795, 0xBDC8F8, 0xF5B1D7, 0xABE3E5, 0xFFF7F2]),
    ("moon-aurora", "Moon Aurora", [0x0C1720, 0xE2F3F2, 0x6FF0C0],
        [0x070F16, 0xFF8390, 0x64E3A9, 0xEBD487, 0x79B6FF, 0xB79CFF, 0x5FDDE0, 0xCFE4E6], [0x6F8D9C, 0xFFA5AF, 0x92F0C6, 0xF4E3AB, 0xA2CCFF, 0xCFBCFF, 0x92EBED, 0xF6FFFF]),
    ("moon-stars", "Moon Stars", [0x0D0F1C, 0xE8EAF6, 0xFFE9B0],
        [0x070812, 0xF58A98, 0x94DCAE, 0xF5D58A, 0x8DB0FA, 0xC2A2F5, 0x86D6E6, 0xD6D9EA], [0x7C82A3, 0xFAABB6, 0xB4EAC7, 0xFAE4AE, 0xB1C9FC, 0xD8C1FA, 0xADE6F1, 0xFFFFFF]),
    ("moon-rain", "Moon Rain", [0x111820, 0xDCE6EE, 0x7CC7F2],
        [0x0A0F15, 0xEF8B8B, 0x8ED3A8, 0xE4CB8B, 0x7DB4EA, 0xB5A5E4, 0x7CCFD8, 0xC9D5DF], [0x748796, 0xF6ABAB, 0xAFE3C3, 0xEFDDAE, 0xA5CDF3, 0xCFC3EF, 0xA6E1E7, 0xF6FAFD]),
    ("moon-noir", "Moon Noir", [0x141414, 0xE8E6E1, 0xFFFFFF],
        [0x0B0B0B, 0xE58B84, 0xAFC9A6, 0xDCCB9A, 0xA3B6CC, 0xC6AFC8, 0xA5C6C6, 0xD4D2CD], [0x86837D, 0xF0ABA5, 0xC8DCC1, 0xEBDEB8, 0xC0CFE0, 0xDAC8DB, 0xC1DADA, 0xFFFFFF]),
    ("moon-blueprint", "Moon Blueprint", [0x0F2440, 0xE6F0FC, 0xFFFFFF],
        [0x0A1A30, 0xFF9A9A, 0x9BE3BE, 0xFFE08F, 0x92C2FF, 0xCFB3FF, 0x8DE0F5, 0xD2E2F5], [0x84A3C8, 0xFFB7B7, 0xBCEFD4, 0xFFEBB4, 0xB6D7FF, 0xE0CDFF, 0xB4ECFA, 0xFFFFFF]),
];

fn rgb(v: u32) -> Rgb8 {
    Rgb8::new((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

pub fn themes() -> impl Iterator<Item = BuiltinTheme> {
    ROWS.iter().map(|(id, name, [ground, words, cursor], plain, bright)| BuiltinTheme {
        id,
        name,
        colors: ThemeColors {
            ansi: std::array::from_fn(|i| rgb(if i < 8 { plain[i] } else { bright[i - 8] })),
            foreground: rgb(*words),
            background: rgb(*ground),
            cursor: rgb(*cursor),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(c: [f64; 3]) -> f64 {
        let f = |v: f64| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
    }
    fn parts(c: Rgb8) -> [f64; 3] {
        [c.r, c.g, c.b].map(|v| v as f64 / 255.)
    }
    fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    /// The words read on the ground and also where an effect lights it the most: with the brightest of its colors laid over
    /// the ground as strongly as an effect ever does ([`crate::config_core::MAX_EFFECT_TINT`]).
    #[test]
    fn words_read_on_the_ground_and_on_the_brightest_spot_of_an_effect() {
        for theme in themes() {
            let c = theme.colors;
            let ground = parts(c.background);
            assert!(contrast(parts(c.foreground), ground) >= 8., "{}", theme.id);
            for (i, color) in c.ansi.iter().enumerate().skip(1) {
                assert!(contrast(parts(*color), ground) >= 4., "{} color {i}: {:.2}", theme.id, contrast(parts(*color), ground));
            }
            let k = crate::config_core::MAX_EFFECT_TINT as f64;
            for tint in [c.ansi[1], c.ansi[3], c.ansi[5], c.ansi[6], c.cursor, c.foreground] {
                let t = parts(tint);
                let lit = std::array::from_fn(|i| ground[i] * (1. - k) + t[i] * k);
                assert!(contrast(parts(c.foreground), lit) >= 4.5, "{}: {:.2}", theme.id, contrast(parts(c.foreground), lit));
            }
        }
    }
}
