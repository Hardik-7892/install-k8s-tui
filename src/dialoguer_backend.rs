use console::style;
use dialoguer::{Confirm, Input, MultiSelect, Select};

use crate::config::*;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn run_wizard() -> Result<Config, Box<dyn std::error::Error>> {
    println!();
    println!(
        "{}",
        style("╔════════════════════════════════════╗").bold().dim()
    );
    println!(
        "{}",
        style(format!("║       k8s-installer v{}         ║", VERSION))
            .bold()
            .cyan()
    );
    println!(
        "{}",
        style("╚════════════════════════════════════╝").bold().dim()
    );
    println!();

    let mut config = Config::new();

    // OS Selection
    let os_items: Vec<&str> = Os::all().iter().map(|(_, name, _)| *name).collect();
    let os_default = 0;
    let os_idx = Select::new()
        .with_prompt("Select your operating system")
        .items(&os_items)
        .default(os_default)
        .interact()?;
    config.os = Some(Os::all()[os_idx].0);

    // Distribution
    let dist_items: Vec<&str> = Distribution::all()
        .iter()
        .map(|(_, name, _)| *name)
        .collect();
    let dist_idx = Select::new()
        .with_prompt("Select Kubernetes distribution")
        .items(&dist_items)
        .default(0)
        .interact()?;
    config.distribution = Some(Distribution::all()[dist_idx].0);

    // Role
    let role_items = ["Master (control-plane)", "Worker (node)"];
    let role_idx = Select::new()
        .with_prompt("What is this node's role?")
        .items(&role_items)
        .default(0)
        .interact()?;
    config.role = Some(if role_idx == 0 {
        Role::Master
    } else {
        Role::Worker
    });

    // Container runtimes
    let runtime_items: Vec<&str> = Runtime::all().iter().map(|(_, name, _)| *name).collect();
    let runtime_indices = MultiSelect::new()
        .with_prompt("Select container runtime(s) (Space to toggle, Enter to confirm)")
        .items(&runtime_items)
        .defaults(&[true, false, false])
        .interact()?;
    config.runtimes = runtime_indices
        .iter()
        .map(|i| Runtime::all()[*i].0)
        .collect();

    if config.runtimes.is_empty() {
        config.runtimes.push(Runtime::Containerd);
        println!("  {} Defaulting to containerd", style("→").dim());
    }

    // CNI (master only)
    if config.role == Some(Role::Master) {
        let cni_items: Vec<&str> = Cni::all().iter().map(|(_, name, _)| *name).collect();
        let cni_idx = Select::new()
            .with_prompt("Select CNI network plugin")
            .items(&cni_items)
            .default(0)
            .interact()?;
        config.cni = Some(Cni::all()[cni_idx].0);
    }

    // Addons (master only)
    if config.role == Some(Role::Master) {
        let addon_items: Vec<&str> = Addon::all().iter().map(|(_, name, _)| *name).collect();
        let addon_indices = MultiSelect::new()
            .with_prompt("Select addons to install (Space to toggle, Enter to confirm)")
            .items(&addon_items)
            .defaults(&[false; 9])
            .interact()?;
        config.addons = addon_indices.iter().map(|i| Addon::all()[*i].0).collect();
    }

    // Worker config
    if config.role == Some(Role::Worker) {
        let ip: String = Input::new()
            .with_prompt("Enter master node IP address")
            .interact_text()?;
        config.worker_master_ip = Some(ip);

        let token: String = Input::new()
            .with_prompt(
                "Enter join token (from master: kubeadm token create --print-join-command)",
            )
            .interact_text()?;
        config.worker_token = Some(token);
    }

    // Review summary
    println!();
    println!(
        "{}",
        style("═══════════════════════════════════════").bold()
    );
    println!(
        "{}",
        style("          Configuration Summary          ")
            .bold()
            .cyan()
    );
    println!(
        "{}",
        style("═══════════════════════════════════════").bold()
    );
    print_summary(&config);
    println!(
        "{}",
        style("═══════════════════════════════════════").bold()
    );
    println!();

    if !Confirm::new()
        .with_prompt("Proceed with this configuration?")
        .default(true)
        .interact()?
    {
        println!("{}", style("Cancelled.").yellow());
        std::process::exit(0);
    }

    // Format selection
    println!();
    let format_items: Vec<&str> = ScriptFormat::all()
        .iter()
        .map(|(_, name, _)| *name)
        .collect();
    let format_idx = Select::new()
        .with_prompt("Select output script format")
        .items(&format_items)
        .default(0)
        .interact()?;
    config.format = ScriptFormat::all()[format_idx].0;

    // Package manager (Windows only)
    if config.format == ScriptFormat::PowerShell {
        let pm_items: Vec<&str> = PackageManager::all()
            .iter()
            .map(|(_, name, _)| *name)
            .collect();
        let pm_idx = Select::new()
            .with_prompt("Select package manager for Windows tool installation")
            .items(&pm_items)
            .default(0)
            .interact()?;
        config.package_manager = PackageManager::all()[pm_idx].0;
    }

    // Output options
    let default_path = if config.format == ScriptFormat::PowerShell {
        "install-k8s.ps1".to_string()
    } else {
        "install-k8s.sh".to_string()
    };
    let path: String = Input::new()
        .with_prompt("Save script as")
        .default(default_path)
        .interact_text()?;
    config.script_path = path;

    config.execute_after = Confirm::new()
        .with_prompt("Execute the script after saving?")
        .default(false)
        .interact()?;

    Ok(config)
}

fn print_summary(config: &Config) {
    let os_name = config
        .os
        .map(|o| {
            Os::all()
                .iter()
                .find(|(v, _, _)| *v == o)
                .map(|(_, n, _)| *n)
                .unwrap_or("?")
        })
        .unwrap_or("Not set");

    let dist_name = config
        .distribution
        .map(|d| {
            Distribution::all()
                .iter()
                .find(|(v, _, _)| *v == d)
                .map(|(_, n, _)| *n)
                .unwrap_or("?")
        })
        .unwrap_or("Not set");

    let role_name = match config.role {
        Some(Role::Master) => "Master (control-plane)",
        Some(Role::Worker) => "Worker (node)",
        None => "Not set",
    };

    let runtime_names: Vec<&str> = config
        .runtimes
        .iter()
        .map(|r| {
            Runtime::all()
                .iter()
                .find(|(v, _, _)| *v == *r)
                .map(|(_, n, _)| *n)
                .unwrap_or("?")
        })
        .collect();

    let cni_name = config
        .cni
        .map(|c| {
            Cni::all()
                .iter()
                .find(|(v, _, _)| *v == c)
                .map(|(_, n, _)| *n)
                .unwrap_or("?")
        })
        .unwrap_or("Not set");

    let addon_names: Vec<&str> = config
        .addons
        .iter()
        .map(|a| {
            Addon::all()
                .iter()
                .find(|(v, _, _)| *v == *a)
                .map(|(_, n, _)| *n)
                .unwrap_or("?")
        })
        .collect();

    println!("  {}  {}", style("OS:").bold(), os_name);
    println!("  {}  {}", style("Distribution:").bold(), dist_name);
    println!("  {}  {}", style("Role:").bold(), role_name);
    println!(
        "  {}  {}",
        style("Runtimes:").bold(),
        runtime_names.join(", ")
    );
    if config.role == Some(Role::Master) {
        println!("  {}  {}", style("CNI:").bold(), cni_name);
        if !addon_names.is_empty() {
            println!("  {}  {}", style("Addons:").bold(), addon_names.join(", "));
        }
    }
    if let Some(ip) = &config.worker_master_ip {
        println!("  {}  {}", style("Master IP:").bold(), ip);
    }
    if let Some(token) = &config.worker_token {
        println!("  {}  {}", style("Token:").bold(), token);
    }
}
