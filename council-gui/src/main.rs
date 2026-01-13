mod app;
mod views;
mod state;

use app::CouncilApp;
use council_core::EngineConfig;
use council_engine::CouncilEngine;
use std::sync::Arc;
use tokio::runtime::Runtime;
use tracing::info;

fn main() -> eframe::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();
    
    info!("Starting Council GUI");
    
    // Create tokio runtime for engine
    let rt = Arc::new(Runtime::new().expect("Failed to create tokio runtime"));
    
    // Create and start engine
    let engine = {
        let _guard = rt.enter();
        let config = EngineConfig::default();
        let engine = Arc::new(CouncilEngine::new(config));
        
        // Start engine
        let engine_clone = engine.clone();
        rt.spawn(async move {
            if let Err(e) = engine_clone.start().await {
                eprintln!("Engine error: {}", e);
            }
        });
        
        engine
    };
    
    // Configure native window options
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1600.0, 1000.0])
            .with_min_inner_size([1200.0, 800.0])
            .with_title("Council - Penetration Testing Platform")
            .with_resizable(true),
        ..Default::default()
    };
    
    // Run the GUI
    eframe::run_native(
        "Council",
        options,
        Box::new(|cc| {
            // Configure dark theme
            let mut style = (*cc.egui_ctx.style()).clone();
            style.visuals = egui::Visuals::dark();
            style.visuals.window_fill = egui::Color32::from_rgb(10, 10, 10);
            style.visuals.panel_fill = egui::Color32::from_rgb(17, 17, 17);
            style.visuals.faint_bg_color = egui::Color32::from_rgb(26, 26, 26);
            style.visuals.extreme_bg_color = egui::Color32::from_rgb(0, 0, 0);
            cc.egui_ctx.set_style(style);
            
            Ok(Box::new(CouncilApp::new(cc, engine, rt)))
        }),
    )
}
