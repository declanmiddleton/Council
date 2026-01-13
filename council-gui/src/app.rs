use crate::state::AppState;
use crate::views::{DashboardView, ListenersView, SessionsView, PayloadsView, LogsView, SettingsView};
use council_engine::CouncilEngine;
use egui::{CentralPanel, SidePanel, Context};
use std::sync::Arc;
use tokio::runtime::Runtime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Dashboard,
    Listeners,
    Sessions,
    Payloads,
    Tools,
    Logs,
    Settings,
}

pub struct CouncilApp {
    state: AppState,
    current_view: View,
    rt: Arc<Runtime>,
}

impl CouncilApp {
    pub fn new(
        _cc: &eframe::CreationContext<'_>,
        engine: Arc<CouncilEngine>,
        rt: Arc<Runtime>,
    ) -> Self {
        Self {
            state: AppState::new(engine, rt.clone()),
            current_view: View::Dashboard,
            rt,
        }
    }
}

impl eframe::App for CouncilApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // Poll engine events
        self.state.poll_events();
        
        // Request continuous repaint for live updates
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
        
        // Sidebar
        SidePanel::left("sidebar")
            .exact_width(240.0)
            .resizable(false)
            .show(ctx, |ui| {
                self.render_sidebar(ui);
            });
        
        // Main content
        CentralPanel::default().show(ctx, |ui| {
            match self.current_view {
                View::Dashboard => DashboardView::render(ui, &mut self.state, &self.rt),
                View::Listeners => ListenersView::render(ui, &mut self.state, &self.rt),
                View::Sessions => SessionsView::render(ui, &mut self.state, &self.rt),
                View::Payloads => PayloadsView::render(ui, &mut self.state, &self.rt),
                View::Tools => self.render_tools_view(ui),
                View::Logs => LogsView::render(ui, &mut self.state),
                View::Settings => SettingsView::render(ui, &mut self.state),
            }
        });
    }
}

impl CouncilApp {
    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.add_space(20.0);
            
            // Title
            ui.vertical_centered(|ui| {
                ui.heading(egui::RichText::new("Council").size(28.0).color(egui::Color32::from_rgb(99, 102, 241)));
                ui.label(egui::RichText::new("Penetration Testing Platform").size(10.0).color(egui::Color32::GRAY));
            });
            
            ui.add_space(30.0);
            ui.separator();
            ui.add_space(10.0);
            
            // Navigation buttons
            self.sidebar_button(ui, "📊 Dashboard", View::Dashboard);
            self.sidebar_button(ui, "📡 Listeners", View::Listeners);
            self.sidebar_button(ui, "💻 Sessions", View::Sessions);
            self.sidebar_button(ui, "🔨 Payloads", View::Payloads);
            self.sidebar_button(ui, "🔧 Tools", View::Tools);
            self.sidebar_button(ui, "📜 Logs", View::Logs);
            self.sidebar_button(ui, "⚙ Settings", View::Settings);
            
            // Push status to bottom
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(10.0);
                
                ui.horizontal(|ui| {
                    ui.label("Engine Status:");
                    ui.label(egui::RichText::new("●").color(egui::Color32::GREEN));
                });
                ui.label(egui::RichText::new("v0.1.0").size(10.0).color(egui::Color32::DARK_GRAY));
                ui.add_space(10.0);
            });
        });
    }
    
    fn sidebar_button(&mut self, ui: &mut egui::Ui, text: &str, view: View) {
        let is_active = self.current_view == view;
        
        let button = egui::Button::new(
            egui::RichText::new(text).size(14.0)
        )
        .fill(if is_active {
            egui::Color32::from_rgba_premultiplied(99, 102, 241, 25)
        } else {
            egui::Color32::TRANSPARENT
        })
        .min_size(egui::vec2(200.0, 36.0));
        
        if ui.add(button).clicked() {
            self.current_view = view;
        }
    }
    
    fn render_tools_view(&mut self, ui: &mut egui::Ui) {
        ui.heading("Tools");
        ui.label("Manage and deploy tools to sessions");
        ui.add_space(20.0);
        
        ui.vertical_centered(|ui| {
            ui.label(egui::RichText::new("🔧").size(48.0));
            ui.add_space(10.0);
            ui.label("No tools configured");
            ui.label(egui::RichText::new("Tools like linpeas.sh, winPEAS, etc. will be managed here").size(12.0).color(egui::Color32::GRAY));
        });
    }
}
