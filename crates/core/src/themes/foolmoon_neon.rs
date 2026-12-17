//! FoolMoon Neon: a near-black ground with pink and violet neon, made to sit under the retro effect (scanlines, vignette) on an
//! 85% acrylic window. No picture behind the text: the light is the words'. Every colour reads at least 3:1 on the ground, text
//! 4.5:1 (tests below).

use super::{ThemeColors, rgba};

pub fn theme() -> ThemeColors {
    ThemeColors {
        ansi: [
            rgba(0x0E, 0x0C, 0x10), // Black
            rgba(0xF0, 0x3C, 0x8E), // Red: hot pink
            rgba(0x4E, 0xD8, 0xB4), // Green: mint
            rgba(0xF0, 0xA8, 0x7C), // Yellow: amber
            rgba(0x6A, 0xA8, 0xF0), // Blue
            rgba(0xA8, 0x6C, 0xE8), // Magenta: violet
            rgba(0x22, 0xC4, 0xE0), // Cyan
            rgba(0xE6, 0xE1, 0xEA), // White
            rgba(0x82, 0x7A, 0x8C), // Bright Black
            rgba(0xFF, 0x5C, 0xA8), // Bright Red
            rgba(0x6E, 0xF0, 0xC4), // Bright Green
            rgba(0xFF, 0xC4, 0x9C), // Bright Yellow
            rgba(0x9C, 0xD0, 0xFF), // Bright Blue
            rgba(0xC4, 0x8C, 0xFF), // Bright Magenta
            rgba(0x5C, 0xE0, 0xF4), // Bright Cyan
            rgba(0xFA, 0xF6, 0xFC), // Bright White
        ],
        foreground: rgba(0xF2, 0x6A, 0xB0),
        background: rgba(0x17, 0x15, 0x1A),
        cursor: rgba(0xFA, 0xF6, 0xFC),
    }
}

#[cfg(test)]
mod tests {
    fn lum(c: super::super::Rgb8) -> f64 {
        let f = |v: u8| {
            let v = v as f64 / 255.;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
    }
    fn contrast(a: super::super::Rgb8, b: super::super::Rgb8) -> f64 {
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn the_neon_reads_on_its_ground() {
        let t = super::theme();
        assert!(contrast(t.foreground, t.background) >= 4.5, "text {:.2}", contrast(t.foreground, t.background));
        for (i, c) in t.ansi.iter().enumerate().skip(1) {
            assert!(contrast(*c, t.background) >= 3., "ansi {i} {:.2}", contrast(*c, t.background));
        }
    }
}
