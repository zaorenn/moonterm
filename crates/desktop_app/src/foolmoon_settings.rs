//! MoonTerm's settings in FoolMoon's Settings (`foolmoon_core::prefs`): the config schema put up as it stands, and what is changed
//! there carried out here, through the same checks and the same writes as a change in MoonTerm's own window. FoolMoon never writes
//! the config file itself.

#[path = "native_settings/model.rs"]
#[allow(dead_code)]
mod model;

use crate::config::{self, AppConfig};
use foolmoon_core::prefs::{self, Item, Kind, Page, Range, Sheet};
use gpui_kit::{App, AsyncApp};
use model::{Model, ModelSources};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::time::Duration;

#[path = "foolmoon_settings_tr.rs"]
mod tr;

const ID: &str = "moonterm";
/// The first sheet waits until the window is long there.
const START: Duration = Duration::from_secs(5);

/// Puts the settings up, and again whenever the config changes; takes what FoolMoon wishes for.
pub(crate) fn start(cx: &mut App) {
    let (tx, rx) = flume::bounded::<()>(1);
    let changed = tx.clone();
    let Ok(watcher) = foolmoon_core::shared::watch(&[&prefs::wish_name(ID)], move |_| {
        let _ = tx.try_send(());
    }) else {
        return;
    };
    std::mem::forget(watcher);
    // the config's own changes come in by the same door
    let changes = config::subscribe_config_changes();
    cx.background_executor()
        .spawn(async move {
            while changes.recv_async().await.is_ok() {
                let _ = changed.try_send(());
            }
        })
        .detach();
    cx.spawn(async move |cx: &mut AsyncApp| {
        // (a change that was made while MoonTerm was closed is not kept waiting for the first sheet)
        if prefs::wishes(ID).is_empty() {
            cx.background_executor().timer(START).await;
        }
        loop {
            cx.update(take);
            if rx.recv_async().await.is_err() {
                return;
            }
        }
    })
    .detach();
}

/// Carries out the wishes, puts up the sheet as it is then, and strikes the wishes out last.
fn take(cx: &mut App) {
    let fonts = crate::font_families::available_font_families(cx.text_system().all_font_names());
    let seen = prefs::wishes(ID);
    for (key, value) in &seen {
        let done = match text_of(value) {
            Some(text) => model::apply_set(key, &text, &fonts),
            None => model::apply_reset(key),
        };
        if let Err(error) = done {
            log::warn!("Settings from FoolMoon: {key}: {error}");
        }
    }
    let mut config_error = None;
    let config = config::load_runtime_config(&mut config_error, "Failed to load config for FoolMoon's Settings").config;
    let appearance = config::system_appearance_from_window(cx.window_appearance());
    cx.background_executor()
        .spawn(async move {
            let sheet = sheet(&config, &fonts, appearance, foolmoon_core::system::turkish());
            if let Err(error) = prefs::show(&sheet).and_then(|()| prefs::settle(ID, &seen)) {
                log::warn!("Settings for FoolMoon: {error}");
            }
        })
        .detach();
}

/// A value as the config file has it; none for "back to the default".
fn text_of(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(text) => Some(text.clone()),
        other => Some(other.to_string()),
    }
}

fn sheet(config: &AppConfig, fonts: &[String], appearance: config::SystemAppearance, turkish: bool) -> Sheet {
    let (errors, themes) = (HashMap::new(), model::theme_entries());
    let rows = |config: &AppConfig| {
        let sources = ModelSources { fonts, themes: &themes, appearance, errors: &errors };
        serde_json::to_value(Model::build(config, &sources)).unwrap_or_default()
    };
    // the theme mode decides which theme rows there are: the defaults are those of the rows shown
    let untouched = rows(&AppConfig { theme_mode: config.theme_mode, ..AppConfig::default() });
    let defaults: HashMap<String, Value> = each(&untouched).map(|(_, _, row)| (text(row, "key"), plain(row))).collect();
    let theme_choices: Vec<prefs::Choice> = themes.iter().map(|t| prefs::Choice { value: json!(t.id), label: t.name.clone() }).collect();

    let model = rows(config);
    let mut pages: Vec<Page> = Vec::new();
    for (page, group, row) in each(&model) {
        let part = text(page, "title");
        let title = text(group, "title");
        let id = format!("{}/{}", text(page, "id"), text(group, "id"));
        let item = item(row, &defaults, &theme_choices, turkish);
        match pages.iter_mut().find(|p| p.id == id) {
            Some(p) => p.items.push(item),
            None => pages.push(Page {
                id,
                title: if turkish { tr::heading(&title) } else { title },
                part: if turkish { tr::heading(&part) } else { part },
                open: "moonterm://settings".into(),
                items: vec![item],
            }),
        }
    }
    Sheet { app: ID.into(), version: env!("CARGO_PKG_VERSION").into(), lang: if turkish { "tr" } else { "en" }.into(), pages }
}

/// Every row with the page and the group it stands in.
fn each(model: &Value) -> impl Iterator<Item = (&Value, &Value, &Value)> {
    fn list<'a>(of: &'a Value, name: &str) -> std::slice::Iter<'a, Value> {
        of[name].as_array().map(Vec::as_slice).unwrap_or_default().iter()
    }
    list(model, "pages").flat_map(|page| list(page, "groups").flat_map(move |group| list(group, "rows").map(move |row| (page, group, row))))
}

fn text(of: &Value, name: &str) -> String {
    of[name].as_str().unwrap_or_default().to_string()
}

/// The row's value as what it is: the schema keeps every value as text.
fn plain(row: &Value) -> Value {
    let value = row["value"].as_str().unwrap_or_default();
    match row["control"].as_str() {
        Some("toggle") => json!(value == "true"),
        Some("slider" | "number") => value.parse::<f64>().map_or(Value::Null, |n| json!(n)),
        // (a font set to its default is named so in the list)
        _ => json!(value),
    }
}

fn item(row: &Value, defaults: &HashMap<String, Value>, themes: &[prefs::Choice], turkish: bool) -> Item {
    let key = text(row, "key");
    let (title, sub) = (text(row, "title"), text(row, "description"));
    let shown = turkish.then(|| tr::row(&key)).flatten();
    let mut words: Vec<String> = row["keywords"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
    if shown.is_some() {
        words.push(title.clone());
    }
    let (title, sub) = shown.map_or((title, sub), |(t, s)| (t.to_string(), s.to_string()));
    let kind = match row["control"].as_str().unwrap_or_default() {
        "toggle" => Kind::Switch,
        "picker" | "link" => Kind::Choice,
        "slider" => Kind::Slider,
        "number" => Kind::Number,
        "color" => Kind::Color,
        _ => Kind::Text,
    };
    let choices = match row["control"].as_str() {
        Some("link") => themes.to_vec(),
        _ => row["choices"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|c| {
                let label = text(c, "label");
                prefs::Choice { value: c["value"].clone(), label: if turkish { tr::choice(&key, &label) } else { label } }
            })
            .collect(),
    };
    let range = (|| Some(Range { min: row["min"].as_f64()?, max: row["max"].as_f64()?, step: row["step"].as_f64()? }))();
    Item {
        default: defaults.get(&key).cloned().unwrap_or_default(),
        value: plain(row),
        later: matches!(key.as_str(), "multiplexer_enabled" | "tab_style" | "native_tab_persistence"),
        key,
        title,
        sub,
        kind,
        choices,
        range,
        words: words.join(" "),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_goes_out_with_a_value_its_own_checks_take() {
        for turkish in [false, true] {
            let s = sheet(&AppConfig::default(), &["Consolas".into()], config::SystemAppearance::Dark, turkish);
            let items: Vec<&Item> = s.pages.iter().flat_map(|p| &p.items).collect();
            assert!(items.len() > 60, "{}", items.len());
            for i in items {
                assert!(i.takes(&i.value), "{}: {}", i.key, i.value);
                assert!(!i.title.is_empty());
                if turkish && i.kind != Kind::Color {
                    assert!(tr::row(&i.key).is_some(), "{} has no Turkish words", i.key);
                }
            }
            assert!(s.item("onboarding_complete").is_none() && s.item("keybind").is_none());
        }
    }

    #[test]
    fn a_wish_becomes_the_text_the_config_has() {
        for (v, t) in [(json!(true), Some("true")), (json!(14), Some("14")), (json!(0.85), Some("0.85")), (json!("block"), Some("block")), (Value::Null, None)] {
            assert_eq!(text_of(&v).as_deref(), t);
        }
        let _: serde_json::Map<String, Value> = serde_json::Map::new();
    }
}
