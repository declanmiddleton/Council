use crate::state::AppState;
use council_core::*;
use egui::{ScrollArea, Ui};
use std::sync::Arc;
use tokio::runtime::Runtime;

pub struct SessionsView;

impl SessionsView {
    pub fn render(ui: &mut Ui, state: &mut AppState, rt: &Arc<Runtime>) {
        // If session is selected, show workspace
        if let Some(session_id) = state.selected_session {
            if let Some(session) = state.sessions.iter().find(|s| s.id == session_id).cloned() {
                Self::render_session_workspace(ui, state, rt, &session);
                return;
            }
        }
        
        // Otherwise show sessions list
        ui.heading("Sessions");
        ui.label("Manage active and historical sessions");
        ui.add_space(20.0);
        
        if state.sessions.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(100.0);
                ui.label(egui::RichText::new("💻").size(48.0));
                ui.add_space(10.0);
                ui.label("No active sessions");
                ui.label(egui::RichText::new("Sessions will appear here when targets connect to your listeners")
                    .size(12.0).color(egui::Color32::GRAY));
            });
        } else {
            egui::Frame::group(ui.style())
                .fill(egui::Color32::from_rgb(17, 17, 17))
                .show(ui, |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        // Table header
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("SESSION ID").size(10.0).strong());
                            ui.separator();
                            ui.label(egui::RichText::new("TARGET").size(10.0).strong());
                            ui.separator();
                            ui.label(egui::RichText::new("OS").size(10.0).strong());
                            ui.separator();
                            ui.label(egui::RichText::new("USER").size(10.0).strong());
                            ui.separator();
                            ui.label(egui::RichText::new("PRIVILEGE").size(10.0).strong());
                            ui.separator();
                            ui.label(egui::RichText::new("STATE").size(10.0).strong());
                            ui.separator();
                            ui.label(egui::RichText::new("ACTIONS").size(10.0).strong());
                        });
                        
                        ui.separator();
                        
                        // Table rows
                        for session in &state.sessions.clone() {
                            Self::render_session_row(ui, state, session);
                        }
                    });
                });
        }
    }
    
    fn render_session_row(ui: &mut Ui, state: &mut AppState, session: &SessionMetadata) {
        ui.horizontal(|ui| {
            ui.label(format!("{}...", &session.id.to_string()[..8]));
            ui.separator();
            ui.label(session.host_info.ip_address.as_ref().unwrap_or(&"unknown".to_string()));
            ui.separator();
            ui.label(format!("{:?}", session.host_info.os_type));
            ui.separator();
            ui.label(session.username.as_ref().unwrap_or(&"unknown".to_string()));
            ui.separator();
            
            let priv_color = match session.privilege {
                PrivilegeLevel::Root | PrivilegeLevel::System | PrivilegeLevel::Administrator => egui::Color32::RED,
                PrivilegeLevel::User => egui::Color32::YELLOW,
                _ => egui::Color32::GRAY,
            };
            ui.label(egui::RichText::new(format!("{:?}", session.privilege)).color(priv_color));
            
            ui.separator();
            
            let state_color = match session.state {
                SessionState::Active => egui::Color32::GREEN,
                SessionState::Background => egui::Color32::YELLOW,
                SessionState::Disconnected => egui::Color32::GRAY,
                _ => egui::Color32::YELLOW,
            };
            ui.label(egui::RichText::new(format!("{:?}", session.state)).color(state_color));
            
            ui.separator();
            
            if ui.button("Open →").clicked() {
                state.selected_session = Some(session.id);
            }
        });
        
        ui.separator();
    }
    
    fn render_session_workspace(ui: &mut Ui, state: &mut AppState, rt: &Arc<Runtime>, session: &SessionMetadata) {
        // Header
        ui.horizontal(|ui| {
            if ui.button("← Back").clicked() {
                state.selected_session = None;
            }
            
            ui.heading(format!("Session: {}...", &session.id.to_string()[..8]));
            
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Background").clicked() {
                    state.selected_session = None;
                    let engine = state.engine.clone();
                    let session_id = session.id;
                    let rt = rt.clone();
                    std::thread::spawn(move || {
                        rt.block_on(async move {
                            if let Some(sess) = engine.get_session(session_id) {
                                sess.background().await;
                            }
                        });
                    });
                }
            });
        });
        
        ui.separator();
        ui.add_space(10.0);
        
        // Two-column layout
        ui.columns(2, |columns| {
            // Left: Terminal output
            columns[0].vertical(|ui| {
                ui.heading("Terminal Output");
                ui.separator();
                
                egui::Frame::group(ui.style())
                    .fill(egui::Color32::BLACK)
                    .show(ui, |ui| {
                        ScrollArea::vertical()
                            .max_height(500.0)
                            .show(ui, |ui| {
                                for line in &state.session_output {
                                    ui.label(egui::RichText::new(line).monospace().color(egui::Color32::LIGHT_GREEN));
                                }
                            });
                    });
                
                ui.add_space(10.0);
                
                // Command input
                ui.horizontal(|ui| {
                    ui.label("$");
                    let response = ui.text_edit_singleline(&mut state.session_command_input);
                    
                    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        let command = state.session_command_input.clone();
                        state.session_output.push(format!("$ {}", &command));
                        state.session_command_input.clear();
                        
                        let engine = state.engine.clone();
                        let session_id = session.id;
                        let rt = rt.clone();
                        
                        std::thread::spawn(move || {
                            rt.block_on(async move {
                                let _ = engine.send_command(session_id, &command).await;
                            });
                        });
                    }
                    
                    if ui.button("Send").clicked() {
                        let command = state.session_command_input.clone();
                        state.session_output.push(format!("$ {}", &command));
                        state.session_command_input.clear();
                        
                        let engine = state.engine.clone();
                        let session_id = session.id;
                        let rt = rt.clone();
                        
                        std::thread::spawn(move || {
                            rt.block_on(async move {
                                let _ = engine.send_command(session_id, &command).await;
                            });
                        });
                    }
                });
            });
            
            // Right: Session info and controls
            columns[1].vertical(|ui| {
                ui.heading("Session Information");
                ui.separator();
                
                egui::Frame::group(ui.style())
                    .fill(egui::Color32::from_rgb(17, 17, 17))
                    .show(ui, |ui| {
                        ui.label(format!("Session ID: {}", session.id));
                        ui.label(format!("Remote: {}", session.remote_addr));
                        ui.label(format!("OS: {:?}", session.host_info.os_type));
                        ui.label(format!("User: {}", session.username.as_ref().unwrap_or(&"unknown".to_string())));
                        ui.label(format!("Privilege: {:?}", session.privilege));
                        ui.label(format!("State: {:?}", session.state));
                    });
                
                ui.add_space(20.0);
                ui.heading("Quick Actions");
                ui.separator();
                
                let quick_commands = vec!["whoami", "pwd", "id", "uname -a", "ifconfig"];
                for cmd in quick_commands {
                    if ui.button(cmd).clicked() {
                        state.session_output.push(format!("$ {}", cmd));
                        
                        let engine = state.engine.clone();
                        let session_id = session.id;
                        let command = cmd.to_string();
                        let rt = rt.clone();
                        
                        std::thread::spawn(move || {
                            rt.block_on(async move {
                                let _ = engine.send_command(session_id, &command).await;
                            });
                        });
                    }
                }
                
                ui.add_space(20.0);
                ui.heading("File Operations");
                ui.separator();
                
                if ui.button("📤 Upload File").clicked() {
                    // TODO: File upload dialog
                }
                if ui.button("📥 Download File").clicked() {
                    // TODO: File download dialog
                }
                if ui.button("🔧 Deploy Tool").clicked() {
                    // TODO: Tool deployment dialog
                }
            });
        });
    }
}
