use crate::state::AppState;
use egui::{ScrollArea, Ui};
use std::sync::Arc;
use tokio::runtime::Runtime;

pub struct DashboardView;

impl DashboardView {
    pub fn render(ui: &mut Ui, state: &mut AppState, _rt: &Arc<Runtime>) {
        ui.heading("Dashboard");
        ui.label("Overview of your penetration testing engagement");
        ui.add_space(20.0);
        
        // Stats cards
        if let Some(stats) = &state.stats {
            ui.horizontal(|ui| {
                Self::stat_card(ui, "💻 Active Sessions", stats.active_sessions, Some(stats.total_sessions));
                Self::stat_card(ui, "📡 Running Listeners", stats.running_listeners, Some(stats.total_listeners));
                Self::stat_card(ui, "🛡️  Compromised Hosts", stats.active_sessions, None);
                Self::stat_card(ui, "🔧 Managed Tools", stats.managed_tools, None);
            });
        }
        
        ui.add_space(20.0);
        
        // Live event feed
        egui::Frame::group(ui.style())
            .fill(egui::Color32::from_rgb(17, 17, 17))
            .show(ui, |ui| {
                ui.set_min_height(500.0);
                
                ui.horizontal(|ui| {
                    ui.heading("Live Event Feed");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Clear").clicked() {
                            state.events.clear();
                        }
                    });
                });
                
                ui.separator();
                
                ScrollArea::vertical().show(ui, |ui| {
                    if state.events.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(100.0);
                            ui.label(egui::RichText::new("No events yet").color(egui::Color32::GRAY));
                        });
                    } else {
                        for event in state.events.iter().take(100) {
                            Self::render_event(ui, event);
                        }
                    }
                });
            });
    }
    
    fn stat_card(ui: &mut Ui, label: &str, value: usize, total: Option<usize>) {
        egui::Frame::group(ui.style())
            .fill(egui::Color32::from_rgb(17, 17, 17))
            .show(ui, |ui| {
                ui.set_min_size(egui::vec2(180.0, 100.0));
                
                ui.label(egui::RichText::new(label).size(12.0).color(egui::Color32::GRAY));
                ui.add_space(10.0);
                
                let value_text = if let Some(t) = total {
                    format!("{} / {}", value, t)
                } else {
                    format!("{}", value)
                };
                
                ui.label(egui::RichText::new(value_text).size(32.0).strong());
            });
    }
    
    fn render_event(ui: &mut Ui, event: &council_core::EventEnvelope) {
        ui.horizontal(|ui| {
            ui.label(event.event.event_type_name());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new(format_time(&event.timestamp)).size(10.0).color(egui::Color32::DARK_GRAY));
            });
        });
        ui.separator();
    }
}

fn format_time(timestamp: &chrono::DateTime<chrono::Utc>) -> String {
    timestamp.format("%H:%M:%S").to_string()
}
