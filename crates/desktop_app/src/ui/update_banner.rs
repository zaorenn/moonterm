//! Desktop update-banner presentation models.

use crate::auto_update::UpdateState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateBannerTone {
    Info,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateBannerAction {
    OpenLauncher,
    ViewReleaseNotes,
    Dismiss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateButtonStyle {
    Primary,
    Secondary,
    Ghost,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateBannerButton {
    pub label: &'static str,
    pub action: UpdateBannerAction,
    pub style: UpdateButtonStyle,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateBannerModel {
    pub badge: &'static str,
    pub message: String,
    pub detail: Option<String>,
    pub version: Option<String>,
    pub tone: UpdateBannerTone,
    pub buttons: Vec<UpdateBannerButton>,
}

impl UpdateBannerModel {
    pub fn from_state(state: &UpdateState) -> Option<Self> {
        match state {
            UpdateState::Available { version } => Some(Self {
                badge: "Update",
                message: format!("Version {version} is out"),
                detail: Some("The FoolMoon launcher checks and installs it.".to_string()),
                version: Some(version.clone()),
                tone: UpdateBannerTone::Info,
                buttons: vec![
                    UpdateBannerButton {
                        label: "Open FoolMoon",
                        action: UpdateBannerAction::OpenLauncher,
                        style: UpdateButtonStyle::Primary,
                    },
                    UpdateBannerButton {
                        label: "View release notes",
                        action: UpdateBannerAction::ViewReleaseNotes,
                        style: UpdateButtonStyle::Secondary,
                    },
                    UpdateBannerButton {
                        label: "Later",
                        action: UpdateBannerAction::Dismiss,
                        style: UpdateButtonStyle::Ghost,
                    },
                ],
            }),
            UpdateState::Error(message) => Some(Self {
                badge: "Update",
                message: "No update check".to_string(),
                detail: Some(message.clone()),
                version: None,
                tone: UpdateBannerTone::Error,
                buttons: vec![UpdateBannerButton {
                    label: "Dismiss",
                    action: UpdateBannerAction::Dismiss,
                    style: UpdateButtonStyle::Ghost,
                }],
            }),
            UpdateState::Idle | UpdateState::UpToDate => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_newer_version_is_installed_by_the_launcher() {
        let model = UpdateBannerModel::from_state(&UpdateState::Available { version: "1.2.3".to_string() })
            .expect("a newer version should render an update banner");
        let actions: Vec<_> = model.buttons.iter().map(|button| button.action).collect();
        assert_eq!(actions, vec![UpdateBannerAction::OpenLauncher, UpdateBannerAction::ViewReleaseNotes, UpdateBannerAction::Dismiss]);
        assert_eq!(model.version.as_deref(), Some("1.2.3"));
    }
}
