use crate::config::CommandTemplate;
use anyhow::{Context, Result};
use tera::{Context as TeraContext, Tera};
pub struct Executor {
    tera: Tera,
}

impl Executor {
    pub fn new() -> Result<Self> {
        let mut tera = Tera::default();
        tera.add_raw_template("inline", "")?;
        Ok(Executor { tera })
    }

    // Changed to &mut self to satisfy the borrow checker
    fn render(&mut self, template_str: &str, ctx: &TeraContext) -> Result<String> {
        self.tera
            .render_str(template_str, ctx)
            .map_err(|e| anyhow::anyhow!("Template rendering failed: {}", e))
    }

    // Changed to &mut self because it calls render()
    pub fn run(&mut self, _alias: &str, cmd_def: &CommandTemplate, user_args: &[String]) -> Result<()> {
        let args_str = user_args.join(" ");
        
        let mut cmd_ctx = TeraContext::new();
        cmd_ctx.insert("args", &args_str);
        cmd_ctx.insert("args_list", user_args);

        let exec_cmd = self.render(&cmd_def.exec, &cmd_ctx)?;

        let output = std::process::Command::new("sh")
            .arg("-c")
            .arg(&exec_cmd)
            .output()
            .context("Failed to execute shell command")?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let exit_code = output.status.code().unwrap_or(-1);

        let mut out_ctx = TeraContext::new();
        out_ctx.insert("stdout", &stdout);
        out_ctx.insert("stderr", &stderr);
        out_ctx.insert("exit_code", &exit_code);
        out_ctx.insert("args", &args_str);

        if output.status.success() {
            if let Some(tmpl) = &cmd_def.success {
                let formatted = self.render(tmpl, &out_ctx)?;
                println!("{}", formatted);
            } else {
                print!("{}", stdout);
            }
        } else {
            if let Some(tmpl) = &cmd_def.error {
                let formatted = self.render(tmpl, &out_ctx)?;
                eprintln!("{}", formatted);
            } else {
                eprintln!("Command failed with exit code {}: {}", exit_code, stderr);
            }
        }

        Ok(())
    }
}