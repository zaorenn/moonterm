use crate::auto_update::{AutoUpdater, UpdateState};
use gpui_kit::{App, Entity, Global};

/// The toast a state is told with, if it is.
fn toast_of(state: &UpdateState) -> Option<(crate::ui::toast::ToastKind, String)> {
    match state {
        UpdateState::Available { version } => Some((crate::ui::toast::ToastKind::Info, format!("Update v{version} available"))),
        UpdateState::Idle | UpdateState::UpToDate | UpdateState::Error(_) => None,
    }
}

/// Update toasts for the app-wide updater. The toast queue is global too, so
/// one app-level observer emits them; per-window observers would repeat
/// every toast once per open window.
#[derive(Default)]
pub(super) struct UpdateToasts {
    last: Option<UpdateState>,
}

impl Global for UpdateToasts {}

impl UpdateToasts {
    /// Start emitting toasts for `updater`; later calls (from other windows)
    /// do nothing.
    pub(super) fn observe(updater: &Entity<AutoUpdater>, cx: &mut App) {
        if cx.has_global::<Self>() {
            return;
        }
        cx.set_global(Self::default());
        cx.observe(updater, |updater, cx| {
            let state = updater.read(cx).state.clone();
            let this = cx.global_mut::<Self>();
            if this.last.as_ref() != Some(&state) {
                if let Some((kind, message)) = toast_of(&state) {
                    crate::ui::toast::enqueue_toast(kind, message, None);
                }
                this.last = Some(state);
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_newer_version_is_told_with_a_toast() {
        let told = toast_of(&UpdateState::Available { version: "0.1.79".to_string() });
        assert_eq!(told, Some((crate::ui::toast::ToastKind::Info, "Update v0.1.79 available".to_string())));
        assert_eq!(toast_of(&UpdateState::UpToDate), None);
    }
}
