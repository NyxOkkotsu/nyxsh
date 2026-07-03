use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType},
};
use std::io::{stdout, BufRead, Write};
use std::process::Command;

mod completion;
mod highlight;
mod history;
mod plugin;
mod prompt;

fn run_command(trimmed: &str, current_dir: &mut std::path::PathBuf, last_status: &mut i32) -> bool {
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    if parts.is_empty() {
        return true;
    }

    if parts[0] == "nyxsh-plugin" {
        if parts.len() > 2 {
            match parts[1] {
                "--search" => plugin::PluginManager::search(parts[2]),
                "--install" => plugin::PluginManager::install(parts[2]),
                "--remove" => plugin::PluginManager::remove(parts[2]),
                _ => eprintln!("Usage: nyxsh-plugin [--search | --install | --remove] <query>"),
            }
        } else {
            eprintln!("Usage: nyxsh-plugin [--search | --install | --remove] <query>");
        }
        return true;
    }

    match parts[0] {
        "exit" => return false,
        "cd" => {
            let target = parts.get(1).map(|s| *s).unwrap_or("~");
            let target_path = if target == "~" {
                dirs::home_dir().unwrap_or(current_dir.clone())
            } else {
                current_dir.join(target)
            };
            if std::env::set_current_dir(&target_path).is_ok() {
                if let Ok(new_dir) = std::env::current_dir() {
                    *current_dir = new_dir;
                }
                *last_status = 0;
            } else {
                eprintln!("nyxsh: cd: no such file or directory: {}", target);
                *last_status = 1;
            }
        }
        _ => {
            let mut load_script = dirs::config_dir().unwrap_or_else(std::path::PathBuf::new);
            load_script.push("nyxsh");
            load_script.push("load_plugins.zsh");

            let zsh_command = format!(
                "cd \"{}\"; [ -f ~/.nyxshrc ] && source ~/.nyxshrc; [ -f \"{}\" ] && source \"{}\"; {}",
                current_dir.to_str().unwrap_or("."),
                load_script.to_str().unwrap_or(""),
                load_script.to_str().unwrap_or(""),
                trimmed
            );

            let output = Command::new("zsh")
                .args(["-c", &zsh_command])
                .status();

            match output {
                Ok(status) => {
                    *last_status = status.code().unwrap_or(0);
                }
                Err(_) => {
                    eprintln!("nyxsh: execution error via zsh bridge");
                    *last_status = 1;
                }
            }
        }
    }
    true
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        if args[1] == "--version" || args[1] == "-v" {
            println!("nyxsh 1.0.0");
        } else if args[1] == "-c" && args.len() > 2 {
            let mut load_script = dirs::config_dir().unwrap_or_else(std::path::PathBuf::new);
            load_script.push("nyxsh");
            load_script.push("load_plugins.zsh");
            let zsh_command = format!(
                "[ -f ~/.nyxshrc ] && source ~/.nyxshrc; [ -f \"{}\" ] && source \"{}\"; {}",
                load_script.to_str().unwrap_or(""),
                load_script.to_str().unwrap_or(""),
                args[2]
            );
            let _ = Command::new("zsh").args(["-c", &zsh_command]).status();
        }
        return Ok(());
    }

    std::env::set_var("SHELL", "/usr/local/bin/nyxsh");
    plugin::PluginManager::regenerate_load_script();

    let mut history = history::History::load();
    let mut current_dir = std::env::current_dir()?;
    let mut last_status = 0;
    let mut config = prompt::PromptConfig::default();

    if let Some(home) = dirs::home_dir() {
        let rc_path = home.join(".nyxshrc");
        if rc_path.exists() {
            if let Ok(file) = std::fs::File::open(rc_path) {
                let reader = std::io::BufReader::new(file);
                for line in reader.lines().filter_map(Result::ok) {
                    let trimmed = line.trim();
                    if trimmed.is_empty() || trimmed.starts_with('#') {
                        continue;
                    }
                    if trimmed.contains('=') {
                        let parts: Vec<&str> = trimmed.splitn(2, '=').collect();
                        let key = parts[0].trim();
                        let val = parts[1].trim().trim_matches('"');
                        match key {
                            "user_color" => config.user_color = val.to_string(),
                            "host_color" => config.host_color = val.to_string(),
                            "dir_color" => config.dir_color = val.to_string(),
                            "git_color" => config.git_color = val.to_string(),
                            "success_color" => config.success_color = val.to_string(),
                            "error_color" => config.error_color = val.to_string(),
                            "decoration_color" => config.decoration_color = val.to_string(),
                            "prefix_symbol" => config.prefix_symbol = val.to_string(),
                            "prompt_symbol" => config.prompt_symbol = val.to_string(),
                            "show_git" => config.show_git = val == "true",
                            _ => {}
                        }
                        continue;
                    }
                }
            }
        }
    }

    loop {
        let mut input = String::new();
        let mut base_input = String::new();
        let mut cursor_pos = 0;
        let mut history_index = history.len();
        let mut saved_input = String::new();
        let mut show_completions_menu = false;
        let mut completions_to_show = Vec::new();
        let mut menu_index: Option<usize> = None;
        let mut last_menu_lines = 0;

        enable_raw_mode()?;

        print!("\r");
        prompt::render(&current_dir, last_status, &config);
        stdout().flush()?;

        loop {
            if event::poll(std::time::Duration::from_millis(50))? {
                if let Event::Key(key_event) = event::read()? {
                    match key_event.code {
                        KeyCode::Enter => {
                            if last_menu_lines > 0 {
                                for _ in 0..last_menu_lines {
                                    let _ = execute!(stdout(), cursor::MoveDown(1), Clear(ClearType::CurrentLine));
                                }
                                let _ = execute!(stdout(), cursor::MoveUp(last_menu_lines));
                            }
                            print!("\r\n");
                            stdout().flush()?;
                            break;
                        }
                        KeyCode::Char(c) => {
                            if key_event.modifiers.contains(KeyModifiers::CONTROL) && c == 'f' {
                                if cursor_pos == input.len() {
                                    if let Some(suggestion) = history.suggest(&base_input) {
                                        base_input = suggestion;
                                        input = base_input.clone();
                                        cursor_pos = base_input.len();
                                        menu_index = None;
                                        show_completions_menu = false;
                                        completions_to_show.clear();
                                    }
                                }
                                continue;
                            }
                            
                            if key_event.modifiers.contains(KeyModifiers::CONTROL) && c == 'c' {
                                input.clear();
                                if last_menu_lines > 0 {
                                    for _ in 0..last_menu_lines {
                                        let _ = execute!(stdout(), cursor::MoveDown(1), Clear(ClearType::CurrentLine));
                                    }
                                    let _ = execute!(stdout(), cursor::MoveUp(last_menu_lines));
                                }
                                print!("\r\n");
                                stdout().flush()?;
                                break;
                            }
                            
                            base_input.insert(cursor_pos, c);
                            cursor_pos += 1;
                            menu_index = None;
                            input = base_input.clone();
                            
                            if !base_input.trim().is_empty() {
                                completions_to_show = completion::get_completions(&base_input, &current_dir);
                                show_completions_menu = !completions_to_show.is_empty();
                            } else {
                                completions_to_show.clear();
                                show_completions_menu = false;
                            }
                        }
                        KeyCode::Backspace => {
                            if cursor_pos > 0 {
                                cursor_pos -= 1;
                                base_input.remove(cursor_pos);
                                menu_index = None;
                                input = base_input.clone();
                                
                                if !base_input.trim().is_empty() {
                                    completions_to_show = completion::get_completions(&base_input, &current_dir);
                                    show_completions_menu = !completions_to_show.is_empty();
                                } else {
                                    completions_to_show.clear();
                                    show_completions_menu = false;
                                }
                            }
                        }
                        KeyCode::Left => {
                            show_completions_menu = false;
                            completions_to_show.clear();
                            menu_index = None;
                            if cursor_pos > 0 {
                                cursor_pos -= 1;
                            }
                        }
                        KeyCode::Right => {
                            show_completions_menu = false;
                            completions_to_show.clear();
                            menu_index = None;
                            if cursor_pos < base_input.len() {
                                cursor_pos += 1;
                            } else if let Some(suggestion) = history.suggest(&base_input) {
                                base_input = suggestion;
                                input = base_input.clone();
                                cursor_pos = base_input.len();
                            }
                        }
                        KeyCode::Up => {
                            show_completions_menu = false;
                            completions_to_show.clear();
                            menu_index = None;
                            if history.len() > 0 && history_index > 0 {
                                if history_index == history.len() {
                                    saved_input = base_input.clone();
                                }
                                history_index -= 1;
                                if let Some(cmd) = history.get(history_index) {
                                    base_input = cmd.clone();
                                    input = base_input.clone();
                                    cursor_pos = base_input.len();
                                }
                            }
                        }
                        KeyCode::Down => {
                            show_completions_menu = false;
                            completions_to_show.clear();
                            menu_index = None;
                            if history_index < history.len() {
                                history_index += 1;
                                if history_index == history.len() {
                                    base_input = saved_input.clone();
                                } else if let Some(cmd) = history.get(history_index) {
                                    base_input = cmd.clone();
                                }
                                input = base_input.clone();
                                cursor_pos = base_input.len();
                            }
                        }
                        KeyCode::Tab => {
                            if show_completions_menu && !completions_to_show.is_empty() {
                                menu_index = match menu_index {
                                    None => Some(0),
                                    Some(idx) => {
                                        if idx + 1 >= completions_to_show.len() {
                                            None
                                        } else {
                                            Some(idx + 1)
                                        }
                                    }
                                };
                                
                                if let Some(idx) = menu_index {
                                    let selected = &completions_to_show[idx];
                                    let words: Vec<&str> = base_input.split_whitespace().collect();
                                    if base_input.ends_with(' ') || words.is_empty() {
                                        let mut new_input = base_input.clone();
                                        new_input.push_str(selected);
                                        input = new_input;
                                    } else if let Some(last_word) = words.last() {
                                        if let Some(pos) = base_input.rfind(last_word) {
                                            let mut new_input = base_input[..pos].to_string();
                                            new_input.push_str(selected);
                                            input = new_input;
                                        }
                                    }
                                    cursor_pos = input.len();
                                } else {
                                    input = base_input.clone();
                                    cursor_pos = base_input.len();
                                }
                            }
                        }
                        _ => {}
                    }

                    if last_menu_lines > 0 {
                        for _ in 0..last_menu_lines {
                            let _ = execute!(stdout(), cursor::MoveDown(1), Clear(ClearType::CurrentLine));
                        }
                        let _ = execute!(stdout(), cursor::MoveUp(last_menu_lines));
                    }

                    print!("\r");
                    prompt::render(&current_dir, last_status, &config);
                    execute!(stdout(), Clear(ClearType::UntilNewLine))?;

                    highlight::highlight(&input);

                    let mut total_len = input.len();

                    if menu_index.is_none() && cursor_pos == input.len() {
                        if let Some(suggestion) = history.suggest(&base_input) {
                            if suggestion.starts_with(&input) {
                                if let Some(suffix) = suggestion.get(input.len()..) {
                                    highlight::render_suggestion(suffix);
                                    total_len = suggestion.len();
                                }
                            }
                        }
                    }

                    let move_left = total_len - cursor_pos;
                    if move_left > 0 {
                        execute!(stdout(), cursor::MoveLeft(move_left as u16))?;
                    }

                    execute!(stdout(), cursor::SavePosition)?;

                    let mut current_menu_lines = 0;
                    if show_completions_menu && !completions_to_show.is_empty() {
                        print!("\r\n\x1b[38;5;147m╭────────────────────────────────────────────────────────────────────────────╮\x1b[0m\r\n");
                        current_menu_lines += 2;
                        
                        // Perbaikan total panjang baris judul agar sejajar sempurna (diubah dari {:<48} menjadi {:<49})
                        let header_text = format!(" ✿  N Y X S H   T A B L E T{:<49}", "");
                        print!("\x1b[38;5;147m│\x1b[0m\x1b[38;5;218m{}\x1b[0m\x1b[38;5;147m│\x1b[0m\r\n", header_text);
                        current_menu_lines += 1;
                        
                        print!("\x1b[38;5;147m├────────────────────────────────────────────────────────────────────────────┤\x1b[0m\r\n");
                        current_menu_lines += 1;
                        
                        let chunks = completions_to_show.chunks(4);
                        for chunk in chunks {
                            print!("\x1b[38;5;147m│\x1b[0m");
                            for i in 0..4 {
                                if i < chunk.len() {
                                    let item = &chunk[i];
                                    let global_idx = completions_to_show.iter().position(|x| x == item).unwrap();
                                    let is_selected = menu_index == Some(global_idx);
                                    
                                    let mut display_item = String::new();
                                    if item.chars().count() > 17 {
                                        for c in item.chars().take(14) {
                                            display_item.push(c);
                                        }
                                        display_item.push_str("...");
                                    } else {
                                        display_item = item.clone();
                                    }
                                    
                                    let printed_text = format!(" {:<18}", display_item);
                                    
                                    if is_selected {
                                        print!("\x1b[48;5;183m\x1b[38;5;16m{}\x1b[0m", printed_text);
                                    } else {
                                        print!("\x1b[38;5;252m{}\x1b[0m", printed_text);
                                    }
                                } else {
                                    let blank_text = format!("{:<19}", "");
                                    print!("{}", blank_text);
                                }
                            }
                            print!("\x1b[38;5;147m│\x1b[0m\r\n");
                            current_menu_lines += 1;
                        }
                        print!("\x1b[38;5;147m╰────────────────────────────────────────────────────────────────────────────╯\x1b[0m\r\n");
                        current_menu_lines += 1;
                    }
                    last_menu_lines = current_menu_lines;

                    execute!(stdout(), cursor::RestorePosition)?;
                    stdout().flush()?;
                }
            }
        }

        disable_raw_mode()?;
        let trimmed = input.trim();
        if trimmed.is_empty() {
            continue;
        }

        history.add(trimmed.to_string());

        if !run_command(trimmed, &mut current_dir, &mut last_status) {
            break;
        }
    }
    Ok(())
}