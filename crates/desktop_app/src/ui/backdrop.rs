//! What stands behind the words of the terminal: an effect of light (VHS, CRT, stars…) and the user's own logo or picture. Both
//! lie under the text, so it stays as bright as the theme makes it, and over the whole surface, padding included, so no frame
//! shows around the text. The effects stand still: they are plain quads drawn with the frame and cost nothing in between.
//! Settings > Appearance paints the same ones on its cards.

use crate::colors::TerminalColors;
use gpui_kit::{
    AnyElement, Background, Bounds, Hsla, IntoElement, ObjectFit, ParentElement, PathBuilder, Pixels, Rgba, Styled, StyledImage,
    Window, canvas, div, fill, img, linear_color_stop, linear_gradient, point, px, size,
};
use moonterm_core::config_core::{AppConfig, BackgroundImagePosition, MAX_EFFECT_TINT, ScreenEffect};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Backdrop {
    pub(crate) effect: ScreenEffect,
    /// 0 to 1.
    pub(crate) strength: f32,
    image: Option<PathBuf>,
    /// The picture's share of the window's shorter side, 0 to 1.
    image_size: f32,
    image_opacity: f32,
    image_position: BackgroundImagePosition,
}

impl Backdrop {
    pub(crate) fn from_config(config: &AppConfig) -> Self {
        let share = |percent: f32| (percent / 100.0).clamp(0.0, 1.0);
        Self {
            effect: config.screen_effect,
            strength: share(config.screen_effect_strength),
            image: config.background_image.as_deref().map(|path| path.trim().trim_matches('"')).filter(|path| !path.is_empty()).map(PathBuf::from),
            image_size: share(config.background_image_size).max(0.02),
            image_opacity: share(config.background_image_opacity),
            image_position: config.background_image_position,
        }
    }

    pub(crate) fn of_effect(effect: ScreenEffect, strength: u8) -> Self {
        Self {
            effect,
            strength: f32::from(strength) / 100.0,
            image: None,
            image_size: 0.4,
            image_opacity: 0.2,
            image_position: BackgroundImagePosition::Center,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        (self.effect == ScreenEffect::Off || self.strength <= 0.0) && (self.image.is_none() || self.image_opacity <= 0.0)
    }

    /// Fills the element it is put in, which has to be positioned.
    pub(crate) fn element(&self, colors: &TerminalColors) -> Option<AnyElement> {
        if self.is_empty() {
            return None;
        }
        let (effect, strength, palette) = (self.effect, self.strength, Palette::of(colors));
        let light = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| Painter { window, bounds, strength, palette }.paint(effect),
        )
        .absolute()
        .size_full();
        Some(div().absolute().top_0().left_0().size_full().overflow_hidden().child(light).children(self.picture()).into_any_element())
    }

    fn picture(&self) -> Option<AnyElement> {
        let path = self.image.clone()?;
        if self.image_position == BackgroundImagePosition::Fill {
            return Some(img(path).absolute().top_0().left_0().size_full().object_fit(ObjectFit::Cover).opacity(self.image_opacity).into_any_element());
        }
        let place = div().absolute().top_0().left_0().size_full().p(px(18.0)).flex();
        let place = match self.image_position {
            BackgroundImagePosition::TopLeft => place.items_start().justify_start(),
            BackgroundImagePosition::TopRight => place.items_start().justify_end(),
            BackgroundImagePosition::BottomLeft => place.items_end().justify_start(),
            BackgroundImagePosition::BottomRight => place.items_end().justify_end(),
            BackgroundImagePosition::Center | BackgroundImagePosition::Fill => place.items_center().justify_center(),
        };
        let share = gpui_kit::relative(self.image_size);
        Some(place.child(img(path).w(share).h(share).object_fit(ObjectFit::Contain).opacity(self.image_opacity)).into_any_element())
    }
}

#[derive(Clone, Copy)]
struct Palette {
    ink: Rgba,
    hot: Rgba,
    warm: Rgba,
    violet: Rgba,
    cool: Rgba,
    accent: Rgba,
}

impl Palette {
    fn of(colors: &TerminalColors) -> Self {
        Self { ink: colors.foreground, hot: colors.ansi[1], warm: colors.ansi[3], violet: colors.ansi[5], cool: colors.ansi[6], accent: colors.cursor }
    }
}

struct Painter<'a> {
    window: &'a mut Window,
    bounds: Bounds<Pixels>,
    strength: f32,
    palette: Palette,
}

/// A number from 0 to 1 that is always the same for the same place in a list.
fn chance(index: usize, salt: u32) -> f32 {
    let mut n = (index as u32).wrapping_mul(0x9E37_79B1) ^ salt.wrapping_mul(0x85EB_CA6B);
    n ^= n >> 15;
    n = n.wrapping_mul(0x2C1B_3C6D);
    n ^= n >> 12;
    n = n.wrapping_mul(0x297A_2D39);
    n ^= n >> 15;
    (n % 10_000) as f32 / 10_000.0
}

impl Painter<'_> {
    /// `share` of the most an effect may light a spot, at full strength.
    fn tint(&self, color: Rgba, share: f32) -> Hsla {
        Rgba { a: MAX_EFFECT_TINT * share.clamp(0.0, 1.0) * self.strength, ..color }.into()
    }

    fn shade(&self, share: f32) -> Hsla {
        Rgba { r: 0.0, g: 0.0, b: 0.0, a: share * self.strength }.into()
    }

    /// A rectangle in shares of the surface.
    fn part(&self, x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        let b = self.bounds;
        Bounds::new(point(b.origin.x + b.size.width * x, b.origin.y + b.size.height * y), size(b.size.width * w, b.size.height * h))
    }

    /// A rectangle in pixels from the surface's corner.
    fn spot(&self, x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(self.bounds.origin + point(px(x), px(y)), size(px(w), px(h)))
    }

    fn quad(&mut self, bounds: Bounds<Pixels>, color: impl Into<Background>) {
        self.window.paint_quad(fill(bounds, color));
    }

    fn fade(angle: f32, from: Hsla, to: Hsla) -> Background {
        linear_gradient(angle, linear_color_stop(from, 0.0), linear_color_stop(to, 1.0))
    }

    /// From `color` at one edge (`angle` points away from it) to nothing.
    fn glow(&mut self, bounds: Bounds<Pixels>, angle: f32, color: Hsla) {
        self.quad(bounds, Self::fade(angle, color, color.opacity(0.0)));
    }

    fn extent(&self) -> (f32, f32) {
        (f32::from(self.bounds.size.width), f32::from(self.bounds.size.height))
    }

    fn lines(&mut self, pitch: f32, color: Hsla) {
        let (w, h) = self.extent();
        for row in 0..(h / pitch).ceil() as usize {
            let line = self.spot(0.0, row as f32 * pitch, w, 1.0);
            self.quad(line, color);
        }
    }

    fn vignette(&mut self, share: f32) {
        let deep = self.shade(share);
        for (x, y, w, h, angle) in [(0.0, 0.0, 1.0, 0.18, 180.0), (0.0, 0.82, 1.0, 0.18, 0.0), (0.0, 0.0, 0.12, 1.0, 90.0), (0.88, 0.0, 0.12, 1.0, 270.0)] {
            let edge = self.part(x, y, w, h);
            self.glow(edge, angle, deep);
        }
    }

    /// A low sun cut by the horizon's stripes, made of thin strips, so that whatever is behind the window still shows between them.
    fn sun(&mut self, center_x: f32, center_y: f32, radius: f32, top: Rgba, bottom: Rgba, share: f32) {
        let strips = (radius * 2.0 / 2.0).ceil().max(1.0) as usize;
        for strip in 0..strips {
            let t = (strip as f32 + 0.5) / strips as f32;
            let low = (t - 0.45) / 0.55;
            if low > 0.0 && (low * 5.0).fract() < 0.18 + 0.42 * low {
                continue;
            }
            let dy = (t * 2.0 - 1.0) * radius;
            let half = (radius * radius - dy * dy).max(0.0).sqrt();
            let mix = |a: f32, b: f32| a + (b - a) * t;
            let color = Rgba { r: mix(top.r, bottom.r), g: mix(top.g, bottom.g), b: mix(top.b, bottom.b), a: 1.0 };
            let (bounds, color) = (self.spot(center_x - half, center_y + dy, half * 2.0, 2.0), self.tint(color, share));
            self.quad(bounds, color);
        }
    }

    fn stars(&mut self, per_area: f32, below: f32) {
        let (w, h) = self.extent();
        let count = ((w * h * below / per_area) as usize).clamp(14, 260);
        for star in 0..count {
            let bright = chance(star, 3).powi(3);
            let dot = 1.0 + (bright * 2.0).round();
            let (x, y) = ((chance(star, 1) * w).round(), (chance(star, 2) * h * below).round());
            let color = if star % 5 == 0 { self.palette.warm } else { self.palette.ink };
            let color = self.tint(color, 0.45 + 0.55 * bright);
            let bounds = self.spot(x, y, dot, dot);
            self.window.paint_quad(fill(bounds, color).corner_radii(px(dot / 2.0)));
        }
    }

    fn paint(mut self, effect: ScreenEffect) {
        let p = self.palette;
        let (w, h) = self.extent();
        if w <= 0.0 || h <= 0.0 || self.strength <= 0.0 {
            return;
        }
        match effect {
            ScreenEffect::Off => {}
            ScreenEffect::Moonlight => {
                let (a, b) = (self.tint(p.accent, 0.55), self.tint(p.ink, 0.28));
                let (low, high) = (self.part(0.0, 0.45, 1.0, 0.55), self.part(0.0, 0.0, 1.0, 0.4));
                self.glow(low, 330.0, a);
                self.glow(high, 160.0, b);
            }
            ScreenEffect::Scanlines => {
                let line = self.tint(p.ink, 0.22);
                self.lines(3.0, line);
            }
            ScreenEffect::Vhs => {
                let line = self.tint(p.ink, 0.2);
                self.lines(3.0, line);
                // the colors run apart at the sides
                let (hot, cool) = (self.tint(p.hot, 0.6), self.tint(p.cool, 0.6));
                let (left, right) = (self.part(0.0, 0.0, 0.22, 1.0), self.part(0.78, 0.0, 0.22, 1.0));
                self.glow(left, 90.0, hot);
                self.glow(right, 270.0, cool);
                // tracking: bands where the tape slips, each with a bright torn edge
                for (band, y) in [0.17, 0.58, 0.83].into_iter().enumerate() {
                    let body = self.tint(if band % 2 == 0 { p.violet } else { p.cool }, 0.5);
                    let bounds = self.part(0.0, y, 1.0, 0.07);
                    self.glow(bounds, 0.0, body);
                    for tear in 0..14 {
                        let (x, len) = (chance(tear, 11 + band as u32) * w, w * (0.02 + 0.09 * chance(tear, 21 + band as u32)));
                        let dy = (chance(tear, 31 + band as u32) * 9.0).round();
                        let (bounds, color) = (self.spot(x, h * (y + 0.07) - dy, len, 1.0), self.tint(p.ink, 0.8));
                        self.quad(bounds, color);
                    }
                }
            }
            ScreenEffect::Crt => {
                let (glow, line) = (self.tint(p.accent, 0.36), self.tint(p.ink, 0.2));
                let (upper, lower) = (self.part(0.0, 0.0, 1.0, 0.5), self.part(0.0, 0.5, 1.0, 0.5));
                self.glow(upper, 0.0, glow);
                self.glow(lower, 180.0, glow);
                self.lines(3.0, line);
                self.vignette(0.5);
            }
            ScreenEffect::Phosphor => {
                let (grille, glow) = (self.tint(p.accent, 0.2), self.tint(p.accent, 0.42));
                for column in 0..(w / 4.0).ceil() as usize {
                    let bounds = self.spot(column as f32 * 4.0, 0.0, 1.0, h);
                    self.quad(bounds, grille);
                }
                let low = self.part(0.0, 0.35, 1.0, 0.65);
                self.glow(low, 0.0, glow);
            }
            ScreenEffect::Grid => {
                let horizon = (h * 0.64).round();
                self.stars(9_000.0, 0.55);
                self.sun(w * 0.5, horizon - h * 0.1, h.min(w) * 0.2, p.warm, p.hot, 0.8);
                let (sky, line) = (self.tint(p.violet, 0.6), self.tint(p.hot, 0.75));
                let above = self.spot(0.0, horizon - h * 0.25, w, h * 0.25);
                self.glow(above, 0.0, sky);
                for step in 0..11 {
                    let t = step as f32 / 10.0;
                    let bounds = self.spot(0.0, horizon + (h - horizon) * t * t, w, 1.0);
                    self.quad(bounds, line);
                }
                let mut rays = PathBuilder::stroke(px(1.0));
                let at = |x: f32, y: f32| self.bounds.origin + point(px(x), px(y));
                for ray in -12_i32..=12 {
                    let k = ray as f32;
                    // cut where the ray leaves the surface at the side
                    let (from, to) = (w * 0.5 + k * w * 0.045, w * 0.5 + k * w * 0.2);
                    let t = if to < 0.0 { from / (from - to) } else if to > w { (w - from) / (to - from) } else { 1.0 };
                    if t > 0.0 {
                        rays.move_to(at(from, horizon));
                        rays.line_to(at(from + (to - from) * t, horizon + (h - horizon) * t));
                    }
                }
                if let Ok(path) = rays.build() {
                    self.window.paint_path(path, line);
                }
            }
            ScreenEffect::Sunset => {
                let (hot, violet) = (self.tint(p.hot, 0.8), self.tint(p.violet, 0.5));
                let (low, high) = (self.part(0.0, 0.42, 1.0, 0.58), self.part(0.0, 0.0, 1.0, 0.6));
                self.glow(low, 0.0, hot);
                self.glow(high, 180.0, violet);
                self.sun(w * 0.76, h * 0.7, h.min(w) * 0.22, p.warm, p.hot, 0.85);
            }
            ScreenEffect::Aurora => {
                for curtain in 0..44 {
                    let t = curtain as f32 / 44.0;
                    let wave = ((t * 9.0).sin() + (t * 4.3 + 1.0).sin()) * 0.25 + 0.5;
                    let color = if t < 0.38 { p.accent } else if t < 0.7 { p.cool } else { p.violet };
                    let color = self.tint(color, 0.25 + 0.65 * wave);
                    let (top, tall) = (0.04 + 0.1 * wave, 0.34 + 0.3 * wave);
                    let bounds = self.part(t, top, 1.0 / 44.0, tall);
                    self.glow(bounds, 0.0, color);
                }
                self.stars(16_000.0, 0.9);
            }
            ScreenEffect::Stars => {
                let glow = self.tint(p.violet, 0.45);
                let low = self.part(0.0, 0.4, 1.0, 0.6);
                self.glow(low, 0.0, glow);
                self.stars(5_200.0, 1.0);
            }
            ScreenEffect::Rain => {
                let glow = self.tint(p.cool, 0.4);
                let low = self.part(0.0, 0.55, 1.0, 0.45);
                self.glow(low, 0.0, glow);
                for drop in 0..((w * h / 7_000.0) as usize).clamp(16, 240) {
                    let len = 18.0 + 46.0 * chance(drop, 6);
                    let bounds = self.spot((chance(drop, 4) * w).round(), chance(drop, 5) * h, 1.0, len);
                    let color = self.tint(p.cool, 0.35 + 0.65 * chance(drop, 7));
                    self.glow(bounds, 0.0, color);
                }
            }
            ScreenEffect::Film => {
                self.vignette(0.55);
                for grain in 0..((w * h / 2_600.0) as usize).clamp(40, 520) {
                    let bounds = self.spot((chance(grain, 8) * w).round(), (chance(grain, 9) * h).round(), 1.0, 1.0);
                    let color = self.tint(p.ink, 0.3 + 0.5 * chance(grain, 10));
                    self.quad(bounds, color);
                }
                for scratch in 0..5 {
                    let bounds = self.spot((chance(scratch, 12) * w).round(), h * 0.6 * chance(scratch, 13), 1.0, h * (0.2 + 0.4 * chance(scratch, 14)));
                    let color = self.tint(p.ink, 0.32);
                    self.quad(bounds, color);
                }
            }
            ScreenEffect::Blueprint => {
                for (pitch, share) in [(20.0, 0.16), (100.0, 0.3)] {
                    let color = self.tint(p.ink, share);
                    self.lines(pitch, color);
                    for column in 0..(w / pitch).ceil() as usize {
                        let bounds = self.spot(column as f32 * pitch, 0.0, 1.0, h);
                        self.quad(bounds, color);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_drawn_when_there_is_nothing_to_show() {
        let mut config = AppConfig::default();
        assert!(Backdrop::from_config(&config).is_empty(), "the default is the plain look of the launcher");
        config.screen_effect = ScreenEffect::Vhs;
        assert!(!Backdrop::from_config(&config).is_empty());
        config.screen_effect_strength = 0.0;
        assert!(Backdrop::from_config(&config).is_empty());
        config.background_image = Some("\"C:\\logo.png\"".into());
        let with_logo = Backdrop::from_config(&config);
        assert!(!with_logo.is_empty());
        assert_eq!(with_logo.image, Some(PathBuf::from("C:\\logo.png")), "a path copied from Explorer has quotes");
    }

    #[test]
    fn chance_spreads_over_the_whole_range() {
        let list: Vec<f32> = (0..400).map(|i| chance(i, 1)).collect();
        let mean = list.iter().sum::<f32>() / 400.0;
        assert!((0.42..0.58).contains(&mean), "{mean}");
        assert!(list.iter().any(|v| *v < 0.05) && list.iter().any(|v| *v > 0.95));
    }
}
