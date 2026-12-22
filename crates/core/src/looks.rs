//! Looks: a theme and what is painted behind the words, picked together with one click in Settings > Appearance.

use crate::config_core::ScreenEffect;

pub struct Look {
    pub id: &'static str,
    pub name: &'static str,
    pub theme: &'static str,
    pub effect: ScreenEffect,
    /// 0 to 100.
    pub strength: u8,
}

const fn look(id: &'static str, name: &'static str, theme: &'static str, effect: ScreenEffect, strength: u8) -> Look {
    Look { id, name, theme, effect, strength }
}

/// The first is the default: the look of the launcher, with nothing behind the words.
pub const LOOKS: &[Look] = &[
    look("foolmoon", "FoolMoon", "foolmoon", ScreenEffect::Off, 60),
    look("moonlight", "Moonlight", "foolmoon", ScreenEffect::Moonlight, 60),
    look("neon", "Neon Night", "foolmoon-neon", ScreenEffect::Scanlines, 60),
    look("vhs-dusk", "VHS Dusk", "moon-dusk", ScreenEffect::Vhs, 70),
    look("vhs-tape", "VHS Blue", "moon-tape", ScreenEffect::Vhs, 60),
    look("vhs-neon", "VHS Neon", "foolmoon-neon", ScreenEffect::Vhs, 80),
    look("tube", "Amber Tube", "moon-amber", ScreenEffect::Crt, 70),
    look("phosphor", "Green Phosphor", "moon-phosphor", ScreenEffect::Phosphor, 70),
    look("grid", "Night Grid", "moon-grid", ScreenEffect::Grid, 70),
    look("sunset", "Sunset Drive", "moon-sunset", ScreenEffect::Sunset, 70),
    look("aurora", "Aurora", "moon-aurora", ScreenEffect::Aurora, 70),
    look("stars", "Starry Sky", "moon-stars", ScreenEffect::Stars, 80),
    look("rain", "City Rain", "moon-rain", ScreenEffect::Rain, 70),
    look("noir", "Film Noir", "moon-noir", ScreenEffect::Film, 70),
    look("blueprint", "Blueprint", "moon-blueprint", ScreenEffect::Blueprint, 70),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_look_has_a_theme_of_its_own_name_and_only_once() {
        let mut ids = std::collections::HashSet::new();
        for look in LOOKS {
            assert!(ids.insert(look.id), "{}", look.id);
            assert!(crate::themes::builtin_theme(look.theme).is_some(), "{}", look.theme);
            assert!(look.strength <= 100);
        }
        for effect in ScreenEffect::ALL {
            assert!(LOOKS.iter().any(|look| look.effect == *effect), "no look shows {effect:?}");
        }
    }
}
