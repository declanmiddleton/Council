use crate::state::AppState;
use egui::{ScrollArea, Ui};

pub struct LogsView;

impl LogsView {
    pub fn render(ui: &mut Ui, state: &mut AppState) {
        ui.horizontal(|ui| {
            ui.heading("Logs");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Clear Logs").clicked() {
                    state.events.clear();
                }
            });
        });
        ui.label("View all system events and activity");
        ui.add_space(20.0);
        
        if state.events.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(100.0);
                ui.label(egui::RichText::new("📜").size(48.0));
                ui.add_space(10.0);
                ui.label("No events logged yet");
            });
        } else {
            egui::Frame::group(ui.style())
                .fill(egui::Color32::from_rgb(17, 17, 17))
                .show(ui, |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        for event in state.events.iter() {
                            ui.horizontal(|ui| {
                                ui.label(format!("{}", event.timestamp.format("%H:%M:%S")));
                                ui.separator();
                                ui.label(event.event.event_type_name());
                            });
                            ui.separator();
                        }
                    });
                });
        }
    }
}
