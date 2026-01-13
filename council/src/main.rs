use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "council")]
#[command(about = "Council penetration testing platform", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Launch the GUI (default)
    Gui,
    
    /// Show version information
    Version,
}

fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();
    
    let cli = Cli::parse();
    
    match cli.command {
        Some(Commands::Version) => {
            println!("Council v0.1.0");
            println!("Pure Rust penetration testing platform");
        }
        Some(Commands::Gui) | None => {
            // Launch GUI
            println!("Launching Council GUI...");
            std::process::Command::new("council-gui")
                .spawn()
                .expect("Failed to launch GUI");
        }
    }
    
    Ok(())
}
