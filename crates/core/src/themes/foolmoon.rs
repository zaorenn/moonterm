//! The FoolMoon look as a terminal palette: the material chosen in the launcher (Moonstone, Glass, Ceramic, Crystal…), worked out
//! by the same engine as every FoolMoon app (foolmoon-core), so the terminal stands in the same stone as the windows around it.
//! It is read again each time it is asked for: the launcher's change reaches the next window or reload.

use super::{Rgb8, ThemeColors};
use foolmoon_core::{Color, Look, Theme};

fn rgb(c: Color) -> Rgb8 {
    let v = c.rgb();
    Rgb8::new((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn hex(v: u32) -> Color {
    Color((v << 8) | 0xFF)
}

/// The look written in the shared theme.json, or Moonstone when there is none.
pub fn look() -> Look {
    Theme::load().unwrap_or_default().choice.resolve()
}

/// The terminal's colors for a look: its stone behind, its first ink for words, its accent for the cursor; the signal colors are
/// the look's own (ok, warn, bad) and the rest are tuned to read on a light or a dark stone.
pub fn colors_of(look: &Look) -> ThemeColors {
    let t = &look.tokens;
    let light = t.light;
    let tone = |dark: u32, pale: u32| hex(if light { pale } else { dark });
    let (blue, magenta, cyan) = (tone(0x7AA2F7, 0x2F5FD0), tone(0xC792EA, 0x9A3FB0), tone(0x6CC9CF, 0x1E8A92));
    // the bright ones lean toward the ink: lighter on a dark stone, deeper on a light one
    let bright = |c: Color| c.toward(t.ink1, 0.25);
    let (black, white) = if light { (t.ink1, t.sunk) } else { (t.sunk, t.ink2) };
    let ansi = [black, t.bad, t.ok, t.warn, blue, magenta, cyan, white, t.ink3, bright(t.bad), bright(t.ok), bright(t.warn), bright(blue), bright(magenta), bright(cyan), if light { t.raise } else { t.ink1 }];
    ThemeColors { ansi: ansi.map(rgb), foreground: rgb(t.ink1), background: rgb(t.stone), cursor: rgb(t.accent) }
}

pub fn theme() -> ThemeColors {
    colors_of(&look())
}

/// How see-through the window is for a look, and whether what is behind it is blurred: a clear material (Glass, Crystal) lets
/// the desktop through as the other FoolMoon windows do; a solid one (Moonstone, Ceramic…) gives None. Words stay on at least
/// 60% of the stone.
pub fn window_of(look: &Look) -> Option<(f32, bool)> {
    let clear = look.finish.clear;
    (clear >= 0.05).then(|| ((1. - clear).clamp(0.6, 1.) as f32, look.finish.blur >= 4.))
}

#[cfg(test)]
mod tests {
    use super::*;
    use foolmoon_core::{Choice, Material};

    fn lum(c: Rgb8) -> f64 {
        let f = |v: u8| {
            let v = v as f64 / 255.;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
    }
    fn contrast(a: Rgb8, b: Rgb8) -> f64 {
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn clear_materials_let_the_desktop_through_and_solid_ones_do_not() {
        for material in Material::ALL {
            let look = Choice { material, ..Default::default() }.resolve();
            match window_of(&look) {
                Some((opacity, _)) => {
                    assert!(look.finish.clear >= 0.05, "{material:?}");
                    assert!((0.6..1.).contains(&opacity), "{material:?}: {opacity}");
                }
                None => assert!(look.finish.clear < 0.05, "{material:?}"),
            }
        }
        let glass = Choice { material: Material::Glass, ..Default::default() }.resolve();
        assert!(window_of(&glass).is_some_and(|(_, blur)| blur));
    }

    #[test]
    fn every_material_gives_a_terminal_whose_words_read_and_light_ones_are_light() {
        for material in Material::ALL {
            let look = Choice { material, ..Default::default() }.resolve();
            let c = colors_of(&look);
            assert!(contrast(c.foreground, c.background) >= 7., "{material:?}: words on the stone");
            assert_eq!(lum(c.background) > 0.5, look.tokens.light, "{material:?}");
            // what programs print in their colors still reads (WCAG large text at least)
            for (i, a) in c.ansi.iter().enumerate().filter(|(i, _)| ![0, 7, 8, 15].contains(i)) {
                assert!(contrast(*a, c.background) >= 3., "{material:?}: color {i} on the stone ({:.2})", contrast(*a, c.background));
            }
        }
    }
}
