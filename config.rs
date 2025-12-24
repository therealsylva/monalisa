use anyhow::{Context, Result};
use colored::Colorize; // <--- ADDED THIS
use dirs::config_dir;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
// Removed unused: use std::process::Command;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CommandTemplate {
    pub exec: String,
    #[serde(default)]
    pub success: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub globals: HashMap<String, String>,
    pub commands: HashMap<String, CommandTemplate>,
}

impl AppConfig {
    pub fn locate_or_create() -> Result<(PathBuf, Self)> {
        let config_dir = config_dir().context("Could not determine config directory")?;
        let app_config_dir = config_dir.join("monalisa");
        let config_path = app_config_dir.join("config.yaml");

        if !app_config_dir.exists() {
            fs::create_dir_all(&app_config_dir)
                .context("Failed to create configuration directory")?;
        }

        let config = if config_path.exists() {
            let content = fs::read_to_string(&config_path).context("Failed to read config")?;
            serde_yaml::from_str(&content).context("Failed to parse YAML")?
        } else {
            let default = Self::default();
            let yaml = serde_yaml::to_string(&default).context("Failed to serialize default config")?;
            fs::write(&config_path, yaml).context("Failed to write default config")?;
            default
        };

        Ok((config_path, config))
    }

    pub fn save(&self, path: &PathBuf) -> Result<()> {
        let yaml = serde_yaml::to_string(self).context("Failed to serialize config")?;
        fs::write(path, yaml).context("Failed to write config to disk")?;
        Ok(())
    }

    // --- CRUD Operations ---

    pub fn add_command(&mut self, name: String, template: CommandTemplate) -> Result<()> {
        if self.commands.contains_key(&name) {
            anyhow::bail!("Command '{}' already exists. Use `update` to modify it.", name);
        }
        self.commands.insert(name, template);
        Ok(())
    }

    pub fn remove_command(&mut self, name: &str) -> Result<()> {
        self.commands
            .remove(name)
            .with_context(|| format!("Command '{}' not found", name))?;
        Ok(())
    }

    pub fn update_command(&mut self, name: &str, updates: CommandUpdate) -> Result<()> {
        let cmd = self
            .commands
            .get_mut(name)
            .with_context(|| format!("Command '{}' not found", name))?;

        if let Some(exec) = updates.exec {
            cmd.exec = exec;
        }
        if let Some(success) = updates.success {
            cmd.success = Some(success);
        }
        if let Some(error) = updates.error {
            cmd.error = Some(error);
        }
        if let Some(desc) = updates.description {
            cmd.description = Some(desc);
        }
        Ok(())
    }

    pub fn list_commands(&self) {
        println!("{}", "Available Aliases:".bold().underline());
        if self.commands.is_empty() {
            println!("  (No commands defined. Use `monalisa add` to create one.)");
        }
        for (name, def) in &self.commands {
            let desc = def
                .description
                .as_ref()
                .map(|s| s.as_str())
                .unwrap_or("No description");
            println!("  - {}: {}", name.green(), desc);
        }
    }

    pub fn get_command(&self, name: &str) -> Option<&CommandTemplate> {
        self.commands.get(name)
    }
}

#[derive(Default)]
pub struct CommandUpdate {
    pub exec: Option<String>,
    pub success: Option<String>,
    pub error: Option<String>,
    pub description: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut commands = HashMap::new();
        commands.insert(
            "example".to_string(),
            CommandTemplate {
                exec: "echo {{ args }}".to_string(),
                success: Some("Ran example: {{ stdout }}".to_string()),
                error: None,
                description: Some("Example command".to_string()),
            },
        );

        AppConfig {
            globals: HashMap::new(),
            commands,
        }
    }
}