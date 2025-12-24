# monalisa

A production-ready local control terminal for aliased commands. monalisa allows you to define, manage, and execute custom command aliases with templating support directly from your terminal.

## 🎨 Features

- **Command Aliases**: Create shortcuts for complex shell commands
- **Template Support**: Use Tera templating engine for dynamic command execution
- **Multiple Modes**: Interactive REPL, one-shot execution, and configuration management
- **Configurable Output**: Customize success and error message formatting
- **Persistent Storage**: Commands stored in YAML configuration
- **History Support**: Command history in interactive mode

## 🚀 Installation

### Prerequisites
- Rust (1.70 or later)
- Cargo

### Building from Source
```bash
# Clone the repository
git clone https://github.com/yourusername/monalisa.git
cd monalisa

# Build the project
cargo build --release

# Install globally (optional)
cargo install --path .
```

## 📖 Usage

monalisa can operate in three modes:

### 1. Interactive Mode (REPL)
Start the interactive terminal:
```bash
monalisa
```

### 2. One-shot Mode
Execute a command alias directly:
```bash
monalisa -c "alias_name arg1 arg2"
```

### 3. Management Mode
Manage your command aliases using subcommands:
```bash
monalisa [SUBCOMMAND]
```

## ⚙️ Management Commands

### List Commands
Show all configured aliases:
```bash
monalisa list
```

### Show Command Details
Display details of a specific alias:
```bash
monalisa show example
```

### Add Command
Create a new command alias:
```bash
monalisa add -n my_command -e "echo 'Hello {{ args }}'" -d "My custom command"
```

### Update Command
Modify an existing command:
```bash
monalisa update -n my_command -d "Updated description"
```

### Remove Command
Delete a command alias:
```bash
monalisa remove my_command
```

### Configuration Path
Print the path to the configuration file:
```bash
monalisa config-path
```

### Edit Config
Open the configuration file in your default editor:
```bash
monalisa edit-config
```

## 🛠️ Command Configuration

Commands are stored in `~/.config/monalisa/config.yaml`. Each command has the following structure:

```yaml
commands:
  example:
    exec: "echo {{ args }}"
    success: "Ran example: {{ stdout }}"
    error: null
    description: "Example command"
```

### Template Variables

In your command templates, you can use these variables:

- `{{ args }}`: All user arguments as a single string
- `{{ args_list }}`: User arguments as an array
- `{{ stdout }}`: Command's standard output
- `{{ stderr }}`: Command's error output
- `{{ exit_code }}`: Command's exit code

## 🧪 Examples

### Add a Git Alias
```bash
monalisa add -n gs -e "git status" -d "Git status shortcut"
```

### Add a Custom Command with Template
```bash
monalisa add -n greet -e "echo 'Hello {{ args }}!'" -s "Greeting: {{ stdout }}" -d "Personal greeting"
```

### Add a File Search Command
```bash
monalisa add -n ffind -e "find . -name '{{ args }}'" -d "Find files by name"
```

### Add a Command with Error Handling
```bash
monalisa add -n pingcheck -e "ping -c 3 {{ args }}" -s "Successfully pinged: {{ args }}" -e "Ping failed for: {{ args }}" -d "Ping a host with error handling"
```

## 🎮 Interactive Mode

In the interactive REPL mode, you can:

- Execute command aliases directly
- Use `help` to see available commands
- Use `reload` to reload the configuration
- Use `exit` or `quit` to exit
- Use arrow keys for command history

Example session:
```
monalisa> gs
On branch main
Your branch is up to date with 'origin/main'.
nothing to commit, working tree clean

monalisa> greet World
Greeting: Hello World!

monalisa> exit
```

## 💾 Configuration File

The configuration file is located at `~/.config/monalisa/config.yaml` and has the following structure:

```yaml
globals: {}
commands:
  example:
    exec: "echo {{ args }}"
    success: "Ran example: {{ stdout }}"
    error: null
    description: "Example command"
```

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request. For major changes, please open an issue first to discuss what you would like to change.

## 📜 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🆘 Support

If you encounter any issues or have questions, please file an issue on the GitHub repository.