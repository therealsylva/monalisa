use crate::config::AppConfig;
use crate::executor::Executor;
use anyhow::Result;
use colored::Colorize;
use rustyline::DefaultEditor;
use std::path::PathBuf;

const BANNER: &str = r#"
███▄           ▄███  ▒█████   ███▄    █  ▄▄▄          ▒██        ██▓  ██████  ▄▄▄      
 ▓██▒▀▄       ▄▀▒██▒ ▒██▒  ██▒ ██ ▀█   █ ▒████▄        ▒██       ▓██▒▒██    ▒ ▒████▄    
 ▓██░ █▄     █  ░██░ ▒██░  ██▒▓██  ▀█ ██▒▒██  ▀█▄      ▒██       ▒██▒░ ▓██▄   ▒██  ▀█▄  
 ▒██  ░█   █   ░██  ▒██   ██░▓██▒  ▐▌██▒░██▄▄▄▄██     ▒██       ░██░  ▒   ██▒░██▄▄▄▄██ 
 ▒██░  ░█ █░   ░██  ░ ████▓▒░▒██░   ▓██░ ▓█   ▓██▒    ░██████▒  ░██░▒██████ / ▓█   ▓██▒
 ░ ▒░   ░ ░    ░ ▒░ ░ ▒░▒░▒░ ░ ▒░   ▒ ▒  ▒▒   ▓▒█░    ░ ▒░▓  ░  ░▓  ▒ ▒▓▒ ▒ ░ ▒▒   ▓▒█░
 ░ ░░   ░ ░    ░ ░░   ░ ▒ ▒░ ░ ░░   ░ ▒░  ▒   ▒▒ ░    ░ ░ ▒  ░   ▒ ░░ ░▒  ░ ░  ▒   ▒▒ ░
   ░      ░      ░  ░ ░ ░ ▒     ░   ░ ░   ░   ▒         ░ ░      ▒ ░░  ░  ░    ░   ▒   
   ░             ░      ░ ░           ░       ░  ░        ░  ░   ░        ░        ░  ░
"#;

pub struct Repl {
    rl: DefaultEditor,
    history_path: PathBuf,
}

impl Repl {
    pub fn new() -> Result<Self> {
        let mut rl = DefaultEditor::new()?;
        let history_path = dirs::home_dir()
            .map(|p| p.join(".monalisa_history"))
            .unwrap_or_else(|| ".monalisa_history".into());

        if history_path.exists() {
            let _ = rl.load_history(&history_path);
        }

        Ok(Repl { rl, history_path })
    }

    pub fn run(&mut self, config: &mut AppConfig, _config_path: &PathBuf) -> Result<()> {
        let mut executor = Executor::new()?;
        
        // Print the Banner
        println!("{}", BANNER.cyan());
        println!("🎨 {} {}", "monalisa".bold().cyan(), "v2.0.0".dimmed());
        println!("Type 'help' for commands or 'exit' to quit.");

        loop {
            let prompt = format!("{} ", "monalisa>".purple());
            let readline = self.rl.readline(&prompt);

            match readline {
                Ok(line) => {
                    let line = line.trim();
                    if line.is_empty() {
                        continue;
                    }

                    self.rl.add_history_entry(line)?;
                    
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    let cmd = parts[0];
                    let args: Vec<String> = parts[1..].iter().map(|s| s.to_string()).collect();

                    match cmd {
                        "exit" | "quit" => break,
                        "help" => {
                            config.list_commands();
                            println!("\nBuilt-in: exit, reload");
                        }
                        "reload" => {
                            let (_, new_cfg) = AppConfig::locate_or_create()?;
                            *config = new_cfg;
                            println!("Configuration reloaded.");
                        }
                        _ => {
                            if let Some(cmd_def) = config.get_command(cmd) {
                                if let Err(e) = executor.run(cmd, cmd_def, &args) {
                                    eprintln!("{} {}", "[ERROR]".red(), e);
                                }
                            } else {
                                eprintln!("Unknown command: '{}'. Type 'help' to see options.", cmd);
                            }
                        }
                    }
                }
                Err(rustyline::error::ReadlineError::Interrupted) => {
                    println!("CTRL-C");
                    continue;
                }
                Err(rustyline::error::ReadlineError::Eof) => {
                    println!("CTRL-D");
                    break;
                }
                Err(err) => {
                    eprintln!("Error: {:?}", err);
                    break;
                }
            }
        }

        self.rl.save_history(&self.history_path)?;
        Ok(())
    }
}