use std::io::{stdout, Write};
use std::path::Path;
use std::process::Command;

pub struct PromptConfig {
    pub user_color: String,
    pub host_color: String,
    pub dir_color: String,
    pub git_color: String,
    pub success_color: String,
    pub error_color: String,
    pub decoration_color: String,
    pub prefix_symbol: String,
    pub prompt_symbol: String,
    pub show_git: bool,
}

impl Default for PromptConfig {
    fn default() -> Self {
        Self {
            user_color: "153".to_string(),
            host_color: "153".to_string(),
            dir_color: "147".to_string(),
            git_color: "218".to_string(),
            success_color: "121".to_string(),
            error_color: "203".to_string(),
            decoration_color: "212".to_string(),
            prefix_symbol: "(✿ ".to_string(),
            prompt_symbol: "››".to_string(),
            show_git: true,
        }
    }
}

pub fn render(current_dir: &Path, last_status: i32, config: &PromptConfig) {
    let user = std::env::var("USER").unwrap_or_else(|_| "nyx".to_string());
    let host = "host";
    
    let dir_str = current_dir
        .file_name()
        .and_then(|os_str| os_str.to_str())
        .unwrap_or("/");

    print!("\x1b[38;5;{}m{}\x1b[38;5;{}m{}@{}\x1b[38;5;{}m) \x1b[0m", 
        config.decoration_color, config.prefix_symbol, 
        config.user_color, user, host, 
        config.decoration_color
    );
    
    print!("\x1b[38;5;{}m{}\x1b[0m ", config.dir_color, dir_str);

    if config.show_git {
        let git_branch = Command::new("git")
            .args(["rev-parse", "--abbrev-ref", "HEAD"])
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .map(|s| s.trim().to_string());

        if let Some(branch) = git_branch {
            print!("\x1b[38;5;{}m✧ {} ✧ \x1b[0m", config.git_color, branch);
        }
    }

    if last_status == 0 {
        print!("\x1b[38;5;{}m{}\x1b[0m ", config.success_color, config.prompt_symbol);
    } else {
        print!("\x1b[38;5;{}m{}\x1b[0m ", config.error_color, config.prompt_symbol);
    }
    let _ = stdout().flush();
}