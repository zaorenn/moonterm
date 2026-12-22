use super::*;
use crate::ui::backdrop::Backdrop;
use moonterm_core::config_core::AppearanceMode;
use moonterm_core::looks::{LOOKS, Look};

const CARD_WIDTH: f32 = 168.0;
const CARD_HEIGHT: f32 = 92.0;

impl SettingsWindow {
    /// Every look as a small terminal wearing it. A click dresses the open terminals at once.
    pub(super) fn render_looks(&self, cx: &mut Context<Self>) -> AnyElement {
        let cards = LOOKS.iter().map(|look| self.look_card(look, cx)).collect::<Vec<_>>();
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).text_color(self.text_secondary()).child("Looks"))
            .child(div().flex().flex_wrap().gap(px(12.0)).children(cards))
            .into_any_element()
    }

    fn wears(&self, look: &Look) -> bool {
        self.config.theme_mode == AppearanceMode::Manual
            && self.config.theme == look.theme
            && self.config.screen_effect == look.effect
    }

    fn look_card(&self, look: &'static Look, cx: &mut Context<Self>) -> AnyElement {
        let chosen = self.wears(look);
        let theme = crate::theme_library::theme_colors(look.theme).unwrap_or_else(moonterm_core::themes::moonterm);
        let colors = TerminalColors::from_theme_colors(theme);
        let line = |parts: Vec<(Rgba, &'static str)>| {
            div().flex().gap(px(5.0)).children(parts.into_iter().map(|(color, text)| div().text_color(color).child(text)))
        };
        let screen = div()
            .relative()
            .w_full()
            .h(px(CARD_HEIGHT))
            .rounded(px(9.0))
            .overflow_hidden()
            .bg(colors.background)
            .children(Backdrop::of_effect(look.effect, look.strength).element(&colors))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .p(px(10.0))
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .font_family(SharedString::from(self.config.font_family.clone()))
                    .text_size(px(10.5))
                    .line_height(px(14.0))
                    .child(line(vec![(colors.cursor, "~"), (colors.foreground, "git status")]))
                    .child(line(vec![(colors.ansi[2], "+ moon.rs"), (colors.ansi[1], "- old.rs")]))
                    .child(line(vec![(colors.ansi[4], "src"), (colors.ansi[5], "docs"), (colors.ansi[3], "build"), (colors.ansi[6], "web")])),
            );
        let border = if chosen { self.accent() } else { self.card_border_color() };
        let hover = self.accent_with_alpha(0.55);
        div()
            .id(SharedString::from(format!("look-{}", look.id)))
            .w(px(CARD_WIDTH))
            .flex()
            .flex_col()
            .gap(px(5.0))
            .cursor_pointer()
            .child(
                div()
                    .p(px(2.0))
                    .rounded(px(12.0))
                    .border_2()
                    .border_color(border)
                    .when(!chosen, |card| card.hover(move |card| card.border_color(hover)))
                    .child(screen),
            )
            .child(
                div()
                    .px(px(4.0))
                    .text_xs()
                    .text_color(if chosen { self.text_primary() } else { self.text_secondary() })
                    .child(look.name),
            )
            .on_click(cx.listener(move |view, _, _, cx| {
                view.wear(look);
                cx.notify();
            }))
            .into_any_element()
    }

    fn wear(&mut self, look: &Look) {
        let strength = look.strength.to_string();
        let result = config::set_root_settings(&[
            (RootSettingId::ThemeMode, "manual"),
            (RootSettingId::Theme, look.theme),
            (RootSettingId::ScreenEffect, look.effect.as_str()),
            (RootSettingId::ScreenEffectStrength, &strength),
        ]);
        if let Err(error) = result {
            crate::ui::toast::error(error);
            return;
        }
        self.config.theme_mode = AppearanceMode::Manual;
        self.config.theme = look.theme.to_string();
        self.config.screen_effect = look.effect;
        self.config.screen_effect_strength = f32::from(look.strength);
        self.colors = TerminalColors::from_config(&self.config, self.system_appearance);
    }

    pub(super) fn render_background_group(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let percent = |value: f32| format!("{}%", value.round() as i32);
        let mut fields = vec![
            ("screen_effect", EditableField::ScreenEffect, self.config.screen_effect.label().to_string()),
            ("screen_effect_strength", EditableField::ScreenEffectStrength, percent(self.config.screen_effect_strength)),
            ("background_image", EditableField::BackgroundImage, self.config.background_image.clone().unwrap_or_else(|| "none".to_string())),
        ];
        // the rest is about a picture that is there
        if self.config.background_image.is_some() {
            fields.extend([
                ("background_image_size", EditableField::BackgroundImageSize, percent(self.config.background_image_size)),
                ("background_image_opacity", EditableField::BackgroundImageOpacity, percent(self.config.background_image_opacity)),
                ("background_image_position", EditableField::BackgroundImagePosition, self.config.background_image_position.label().to_string()),
            ]);
        }
        let mut rows = Vec::with_capacity(fields.len() + 1);
        for (key, field, value) in fields {
            let meta = Self::setting_metadata_or_fallback(key);
            rows.push(self.render_editable_row(key, field, meta.title, meta.description, value, cx));
            if key == "background_image" {
                rows.push(self.choose_picture_row(cx));
            }
        }
        self.render_settings_group("Effect & logo", rows)
    }

    fn choose_picture_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let (hover, ink) = (self.bg_hover(), self.text_primary());
        let button = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .px(px(12.0))
                .py(px(5.0))
                .rounded(px(SETTINGS_BUTTON_RADIUS))
                .bg(self.bg_input())
                .border_1()
                .border_color(self.card_border_color())
                .text_sm()
                .text_color(ink)
                .cursor_pointer()
                .hover(move |button| button.bg(hover))
                .child(label)
        };
        div()
            .w_full()
            .flex()
            .justify_end()
            .gap(px(8.0))
            .py(px(CARD_ROW_PADDING_Y))
            .px(px(CARD_ROW_PADDING_X))
            .when(self.config.background_image.is_some(), |row| {
                row.child(button("remove-picture", "Remove").on_click(cx.listener(|view, _, _, cx| view.put_picture("none", cx))))
            })
            .child(button("choose-picture", "Choose a file…").on_click(cx.listener(|_, _, _, cx| {
                let chosen = cx.prompt_for_paths(gpui_kit::PathPromptOptions { files: true, directories: false, multiple: false, prompt: None });
                cx.spawn(async move |view: WeakEntity<Self>, cx: &mut AsyncApp| {
                    if let Ok(Ok(Some(paths))) = chosen.await
                        && let Some(path) = paths.first().map(|path| path.to_string_lossy().into_owned())
                    {
                        let _ = view.update(cx, |view, cx| view.put_picture(&path, cx));
                    }
                })
                .detach();
            })))
            .into_any_element()
    }

    fn put_picture(&mut self, path: &str, cx: &mut Context<Self>) {
        if let Err(error) = self.apply_editable_field(EditableField::BackgroundImage, path) {
            crate::ui::toast::error(error);
        }
        cx.notify();
    }
}
