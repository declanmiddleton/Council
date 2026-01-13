use crate::state::AppState;
use council_core::*;
use egui::{ScrollArea, Ui};
use std::sync::Arc;
use tokio::runtime::Runtime;

pub struct ListenersView;

impl ListenersView {
    pub fn render(ui: &mut Ui, state: &mut AppState, rt: &Arc<Runtime>) {
        ui.horizontal(|ui| {
            ui.heading("Listeners");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("➕ Create Listener").clicked() {
                    state.show_create_listener = true;
                }
            });
        });
        ui.label("Manage listeners for incoming connections");
        ui.add_space(20.0);
        
        // Create listener dialog
        if state.show_create_listener {
            Self::render_create_dialog(ui, state, rt);
        }
        
        // Listeners table
        if state.listeners.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(100.0);
                ui.label(egui::RichText::new("📡").size(48.0));
                ui.add_space(10.0);
                ui.label("No listeners configured");
                ui.add_space(5.0);
                if ui.button("Create Your First Listener").clicked() {
                    state.show_create_listener = true;
                }
            });
        } else {
            egui::Frame::group(ui.style())
                .fill(egui::Color32::from_rgb(17, 17, 17))
                .show(ui, |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        // Table header
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("NAME").size(10.0).strong());
                            ui.separator();
                            ui.label(egui::RichText::new("TYPE").size(10.0).strong());
                            ui.separator();
                            ui.label(egui::RichText::new("ADDRESS").size(10.0).strong());
                            ui.separator();
                            ui.label(egui::RichText::new("STATE").size(10.0).strong());
                            ui.separator();
                            ui.label(egui::RichText::new("CONNECTIONS").size(10.0).strong());
                            ui.separator();
                            ui.label(egui::RichText::new("ACTIONS").size(10.0).strong());
                        });
                        
                        ui.separator();
                        
                        // Table rows
                        for listener in &state.listeners.clone() {
                            Self::render_listener_row(ui, state, rt, listener);
                        }
                    });
                });
        }
    }
    
    fn render_listener_row(ui: &mut Ui, state: &AppState, rt: &Arc<Runtime>, listener: &ListenerMetadata) {
        ui.horizontal(|ui| {
            ui.label(&listener.config.name);
            ui.separator();
            ui.label(format!("{:?}", listener.config.listener_type));
            ui.separator();
            ui.label(format!("{}:{}", listener.config.bind_address, listener.config.bind_port));
            ui.separator();
            
            let state_color = match listener.state {
                ListenerState::Running => egui::Color32::GREEN,
                ListenerState::Stopped => egui::Color32::GRAY,
                ListenerState::Error => egui::Color32::RED,
                _ => egui::Color32::YELLOW,
            };
            ui.label(egui::RichText::new(format!("{:?}", listener.state)).color(state_color));
            
            ui.separator();
            ui.label(format!("{}", listener.connection_count));
            ui.separator();
            
            // Action buttons
            let engine = state.engine.clone();
            let listener_id = listener.config.id;
            let rt = rt.clone();
            
            if matches!(listener.state, ListenerState::Running) {
                if ui.button("⏸ Stop").clicked() {
                    std::thread::spawn(move || {
                        rt.block_on(async move {
                            let _ = engine.stop_listener(listener_id).await;
                        });
                    });
                }
            } else {
                if ui.button("▶ Start").clicked() {
                    std::thread::spawn(move || {
                        rt.block_on(async move {
                            let _ = engine.start_listener(listener_id).await;
                        });
                    });
                }
            }
        });
        
        ui.separator();
    }
    
    fn render_create_dialog(ui: &mut Ui, state: &mut AppState, rt: &Arc<Runtime>) {
        egui::Window::new("Create Listener")
            .collapsible(false)
            .resizable(false)
            .show(ui.ctx(), |ui| {
                ui.label("Name:");
                ui.text_edit_singleline(&mut state.listener_name);
                
                ui.add_space(10.0);
                ui.label("Bind Address:");
                ui.text_edit_singleline(&mut state.listener_address);
                
                ui.add_space(10.0);
                ui.label("Port:");
                ui.text_edit_singleline(&mut state.listener_port);
                
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    if ui.button("Create").clicked() {
                        let engine = state.engine.clone();
                        let name = state.listener_name.clone();
                        let address = state.listener_address.clone();
                        let port: u16 = state.listener_port.parse().unwrap_or(4444);
                        let rt = rt.clone();
                        
                        // Execute in background thread
                        std::thread::spawn(move || {
                            rt.block_on(async move {
                                let config = ListenerConfig {
                                    id: ListenerId::new(),
                                    name,
                                    listener_type: ListenerType::ReverseShell,
                                    bind_address: address,
                                    bind_port: port,
                                    transport: TransportType::Tcp,
                                    payload_type: None,
                                };
                                
                                if let Ok(id) = engine.create_listener(config).await {
                                    let _ = engine.start_listener(id).await;
                                }
                            });
                        });
                        
                        state.show_create_listener = false;
                    }
                    
                    if ui.button("Cancel").clicked() {
                        state.show_create_listener = false;
                    }
                });
            });
    }
}
