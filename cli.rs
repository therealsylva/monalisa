use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "monalisa")]
#[command(about = "Production-ready local control terminal for aliased commands", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Execute a command string directly
    #[arg(short = 'c', long = "command", value_name = "CMD_STRING")]
    pub cmd_string: Option<String>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// List all configured aliases
    List,
    /// Show details of a specific alias
    Show { name: String },
    /// Add a new command alias
    Add {
        /// Name of the alias
        name: String,
        /// The shell command to execute (use {{ args }} for user input)
        #[arg(short, long)]
        exec: String,
        /// Success output template
        #[arg(short, long)]
        success: Option<String>,
        /// Error output template
        #[arg(short, long)]
        error: Option<String>,
        /// Description of the command
        #[arg(short, long)]
        description: Option<String>,
    },
    /// Update an existing alias
    Update {
        /// Name of the alias to update
        name: String,
        /// New shell command
        #[arg(short, long)]
        exec: Option<String>,
        /// New success template
        #[arg(short, long)]
        success: Option<String>,
        /// New error template
        #[arg(short, long)]
        error: Option<String>,
        /// New description
        #[arg(short, long)]
        description: Option<String>,
    },
    /// Remove an alias
    Remove { name: String },
    /// Print config file path
    ConfigPath,
    /// Open config file in $EDITOR
    EditConfig,
}