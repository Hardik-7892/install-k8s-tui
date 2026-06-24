pub mod cli;
pub mod config;
pub mod dialoguer_backend;
pub mod generator;
pub mod generator_ps1;
pub mod ratatui_backend;

use clap::Parser;

pub fn run() {
    let args = cli::Args::parse();

    let config = if args.has_non_interactive_config() {
        args.to_config()
    } else if args.simple {
        match dialoguer_backend::run_wizard() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    } else {
        match ratatui_backend::run_wizard() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    };

    let script = generator::generate(&config);
    let path = &config.script_path;

    match std::fs::write(path, &script) {
        Ok(_) => println!("Script saved to {}", path),
        Err(e) => {
            eprintln!("Failed to write script: {}", e);
            std::process::exit(1);
        }
    }

    if config.execute_after {
        println!("Executing {} ...", path);
        let status = std::process::Command::new("bash")
            .arg(path)
            .status()
            .expect("Failed to execute script");
        if !status.success() {
            eprintln!("Script exited with code: {:?}", status.code());
            std::process::exit(1);
        }
    }
}
