use crate::history::undo_last;
use crate::organizer::Organizer;
use clap::{Parser, Subcommand};
use std::time::Duration;

#[derive(Parser)]
#[command(name = "fileguard")]
#[command(about = "Intelligent file organization CLI", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Run {
        #[arg(short, long, default_value = "false")]
        dry_run: bool,
    },
    Watch {
        #[arg(short, long, default_value = "60")]
        interval: u64,
    },
    Undo,
    Search {
        query: String,
    },
    Recent,
    Ai,
}

pub fn execute() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Run { dry_run } => {
            let mut organizer = Organizer::new()?;
            let (moved, skipped) = organizer.run(dry_run)?;
            if dry_run {
                println!("\nDry run complete. Would move {} files, skip {}.", moved, skipped);
            } else {
                println!("\nOrganization complete. Moved {} files, skipped {}.", moved, skipped);
            }
        }
        Commands::Watch { interval } => {
            let mut organizer = Organizer::new()?;
            println!("Watching for changes (interval: {}s)... Press Ctrl+C to stop.", interval);
            loop {
                let (moved, _) = organizer.run(false)?;
                if moved > 0 {
                    println!("Moved {} files.", moved);
                }
                std::thread::sleep(Duration::from_secs(interval));
            }
        }
        Commands::Undo => {
            undo_last()?;
        }
        Commands::Search { query } => {
            let organizer = Organizer::new()?;
            organizer.search(&query)?;
        }
        Commands::Recent => {
            let organizer = Organizer::new()?;
            organizer.recent()?;
        }
        Commands::Ai => {
            println!("AI mode not yet implemented. Coming soon!");
        }
    }

    Ok(())
}