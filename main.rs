mod cli;
mod config;
mod executor;
mod repl;

use anyhow::{Context, Result};
use clap::Parser;
use cli::{Cli, Commands};
use colored::Colorize;
use config::{AppConfig, CommandTemplate};
use executor::Executor;
use repl::Repl;
use std::process::Command;

fn main() -> Result<()> {
    let args = Cli::parse();
    let (config_path, mut config) = AppConfig::locate_or_create()?;
    let mut executor = Executor::new()?; // <--- Added mut

    // 1. Handle Subcommands (Management Mode)
    if let Some(cmd) = args.command {
        match cmd {
            Commands::List => {
                config.list_commands();
            }
            Commands::Show { name } => {
                if let Some(tmpl) = config.get_command(&name) {
                    println!("Name: {}", name.bold());
                    println!("Exec: {}", tmpl.exec);
                    if let Some(s) = &tmpl.success { println!("Success: {}", s); }
                    if let Some(e) = &tmpl.error { println!("Error: {}", e); }
                    if let Some(d) = &tmpl.description { println!("Desc: {}", d); }
                } else {
                    eprintln!("Command '{}' not found.", name);
                }
            }
            Commands::Add { name, exec, success, error, description } => {
                let template = CommandTemplate {
                    exec,
                    success,
                    error,
                    description,
                };
                config.add_command(name.clone(), template)?;
                config.save(&config_path)?;
                println!("{} Added command '{}'.", "[SUCCESS]".green(), name);
            }
            Commands::Update { name, exec, success, error, description } => {
                let updates = config::CommandUpdate { exec, success, error, description };
                config.update_command(&name, updates)?;
                config.save(&config_path)?;
                println!("{} Updated command '{}'.", "[SUCCESS]".green(), name);
            }
            Commands::Remove { name } => {
                config.remove_command(&name)?;
                config.save(&config_path)?;
                println!("{} Removed command '{}'.", "[SUCCESS]".green(), name);
            }
            Commands::ConfigPath => {
                println!("{}", config_path.display());
            }
            Commands::EditConfig => {
                edit_config_file(&config_path)?;
            }
        }
        return Ok(());
    }

    // 2. Handle One-shot Mode (-c)
    if let Some(cmd_str) = args.cmd_string {
        let parts: Vec<&str> = cmd_str.trim().split_whitespace().collect();
        if parts.is_empty() {
            return Ok(());
        }
        let alias = parts[0];
        let args: Vec<String> = parts[1..].iter().map(|s| s.to_string()).collect();
        
        if let Some(cmd_def) = config.get_command(alias) {
            executor.run(alias, cmd_def, &args)?;
        } else {
            eprintln!("Command '{}' not found.", alias);
        }
        return Ok(());
    }

    // 3. Handle Interactive Mode (REPL)
    let mut repl = Repl::new()?;
    repl.run(&mut config, &config_path)?;

    Ok(())
}

fn edit_config_file(path: &std::path::PathBuf) -> Result<()> {
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vi".to_string());
    println!("Opening {} in {}...", path.display(), editor);
    
    let status = Command::new(editor)
        .arg(path)
        .status()
        .context("Failed to spawn editor")?;

    if !status.success() {
        anyhow::bail!("Editor exited with non-zero status");
    }
    Ok(())
}