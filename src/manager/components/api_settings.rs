//! API settings tab - configure the local HTTP control API

use eframe::egui;
use crate::config::profile::GlobalSettings;

#[derive(Default)]
pub struct ApiSettingsState {
    token_buffer: String,
    token_initialized: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ApiSettingsAction {
    None,
    SettingsChanged,
}

pub fn ui(
    ui: &mut egui::Ui,
    global: &mut GlobalSettings,
    state: &mut ApiSettingsState,
) -> ApiSettingsAction {
    let mut action = ApiSettingsAction::None;

    // Sync the editable buffer from config once, so typing doesn't fight
    // with the underlying Option<String>.
    if !state.token_initialized {
        state.token_buffer = global.api.token.clone().unwrap_or_default();
        state.token_initialized = true;
    }

    ui.heading("Control API");
    ui.label(
        "Exposes a local HTTP API for external tools (e.g. a physical macro panel) \
         to read status and switch characters/profiles.",
    );
    ui.add_space(8.0);

    if ui.checkbox(&mut global.api.enabled, "Enable control API").changed() {
        action = ApiSettingsAction::SettingsChanged;
    }

    ui.add_enabled_ui(global.api.enabled, |ui| {
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label("Bind address:");
            if ui.text_edit_singleline(&mut global.api.bind).changed() {
                action = ApiSettingsAction::SettingsChanged;
            }
        });
        ui.label(
            egui::RichText::new(
                "127.0.0.1 = only this machine. 0.0.0.0 = reachable on your LAN (set a token below!).",
            )
            .small()
            .weak(),
        );

        ui.add_space(4.0);

        ui.horizontal(|ui| {
            ui.label("Port:");
            let mut port_str = global.api.port.to_string();
            if ui.text_edit_singleline(&mut port_str).changed()
                && let Ok(port) = port_str.parse::<u16>()
            {
                global.api.port = port;
                action = ApiSettingsAction::SettingsChanged;
            }
        });

        ui.add_space(4.0);

        ui.horizontal(|ui| {
            ui.label("Auth token:");
            if ui.text_edit_singleline(&mut state.token_buffer).changed() {
                global.api.token = if state.token_buffer.trim().is_empty() {
                    None
                } else {
                    Some(state.token_buffer.trim().to_string())
                };
                action = ApiSettingsAction::SettingsChanged;
            }
            if ui.button("Generate").clicked() {
                // NOTE: `uuid` is already a dependency (visible in your Cargo.lock
                // from the tree earlier), so reuse it instead of hand-rolling one.
                state.token_buffer = uuid::Uuid::new_v4().simple().to_string();
                global.api.token = Some(state.token_buffer.clone());
                action = ApiSettingsAction::SettingsChanged;
            }
        });
        ui.label(
            egui::RichText::new(
                "Leave empty to allow unauthenticated access (fine for 127.0.0.1 only).",
            )
            .small()
            .weak(),
        );

        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(
                "Changes to bind address/port require restarting EVE Preview Manager to take effect.",
            )
            .small()
            .color(egui::Color32::from_rgb(230, 180, 80)),
        );
    });

    action
}