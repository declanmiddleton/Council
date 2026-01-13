use crate::state::AppState;
use egui::Ui;

pub struct SettingsView;

impl SettingsView {
    pub fn render(ui: &mut Ui, _state: &mut AppState) {
        ui.heading("Settings");
        ui.label("Configure Council application settings");
        ui.add_space(20.0);
        
        egui::Frame::group(ui.style())
            .fill(egui::Color32::from_rgb(17, 17, 17))
            .show(ui, |ui| {
                ui.set_min_width(500.0);
                
                ui.heading("General Settings");
                ui.separator();
                ui.add_space(10.0);
                
                ui.label("Theme: Dark (Default)");
                ui.add_space(10.0);
                
                ui.label("Engine Status: Running");
                ui.add_space(10.0);
                
                ui.label("Version: 0.1.0");
            });
    }
}
