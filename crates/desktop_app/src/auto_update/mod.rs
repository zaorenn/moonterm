//! Updates of MoonTerm: the FoolMoon launcher looks for a newer version of every app of the family, checks its signature
//! and installs it. MoonTerm reads what the launcher noted (`foolmoon_core::apps`) and opens the launcher's Apps page; it
//! downloads nothing and starts no installer itself. (macOS: Sparkle.)

use gpui_kit::{App, AppContext, Entity, Global, WeakEntity};
use moonterm_core::release_core::{VersionComparison, compare_versions};

#[cfg(target_os = "macos")]
pub mod sparkle;

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateState {
    Idle,
    UpToDate,
    Available { version: String },
    Error(String),
}

/// The one updater shared by every window.
struct GlobalAutoUpdater(Entity<AutoUpdater>);
impl Global for GlobalAutoUpdater {}

pub struct AutoUpdater {
    pub state: UpdateState,
    /// This run already looked by itself.
    tried: bool,
}

impl AutoUpdater {
    pub fn supported_on_current_platform() -> bool {
        cfg!(target_os = "windows")
    }

    /// Returns the app-wide updater, creating it on first use. `None` where
    /// there is no launcher (macOS uses Sparkle).
    pub fn global(cx: &mut App) -> Option<Entity<Self>> {
        if !Self::supported_on_current_platform() {
            return None;
        }
        if let Some(global) = cx.try_global::<GlobalAutoUpdater>() {
            return Some(global.0.clone());
        }
        let updater = cx.new(|_| Self { state: UpdateState::Idle, tried: false });
        cx.set_global(GlobalAutoUpdater(updater.clone()));
        Some(updater)
    }

    /// Looks once per app run; later calls (from each new window) reuse the earlier result.
    pub fn check_if_idle(entity: WeakEntity<Self>, cx: &mut App) {
        let Some(this) = entity.upgrade() else { return };
        if !this.read(cx).tried {
            Self::look(entity, false, cx);
        }
    }

    /// A check the user asked for: also says that there is nothing newer, or no launcher.
    pub fn check(entity: WeakEntity<Self>, cx: &mut App) {
        Self::look(entity, true, cx);
    }

    fn look(entity: WeakEntity<Self>, asked: bool, cx: &mut App) {
        let Some(this) = entity.upgrade() else { return };
        let own = env!("CARGO_PKG_VERSION");
        let launcher = foolmoon_core::apps::find(foolmoon_core::apps::LAUNCHER).is_some();
        let state = said(foolmoon_core::apps::newer("moonterm", own), own, launcher, asked);
        this.update(cx, |this, cx| {
            this.tried = true;
            this.state = state;
            cx.notify();
        });
    }

    /// Opens the launcher's Apps page, where the update is installed.
    pub fn open_launcher(cx: &mut App) {
        cx.background_executor()
            .spawn(async {
                if !foolmoon_core::apps::open_page() {
                    log::warn!("the FoolMoon launcher could not be opened");
                }
            })
            .detach();
    }

    pub fn dismiss(&mut self, cx: &mut gpui_kit::Context<Self>) {
        self.state = UpdateState::Idle;
        cx.notify();
    }
}

/// What the launcher's note says to this version. Pure.
fn said(noted: Option<String>, own: &str, launcher: bool, asked: bool) -> UpdateState {
    if !launcher {
        return if asked {
            UpdateState::Error("Updates come with the FoolMoon launcher, which is not installed here.".into())
        } else {
            UpdateState::Idle
        };
    }
    match noted {
        Some(version) if matches!(compare_versions(own, &version), Ok(VersionComparison::UpdateAvailable)) => UpdateState::Available { version },
        _ => UpdateState::UpToDate,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_higher_version_the_launcher_noted_is_offered() {
        let v = |s: &str| Some(s.to_string());
        assert_eq!(said(v("9.0.0"), "1.0.0", true, false), UpdateState::Available { version: "9.0.0".into() });
        assert_eq!(said(v("0.9.0"), "1.0.0", true, true), UpdateState::UpToDate);
        assert_eq!(said(None, "1.0.0", true, true), UpdateState::UpToDate);
    }

    #[test]
    fn without_the_launcher_only_a_check_the_user_asked_for_says_something() {
        assert_eq!(said(None, "1.0.0", false, false), UpdateState::Idle);
        assert!(matches!(said(None, "1.0.0", false, true), UpdateState::Error(_)));
    }
}
