use std::fs;
use std::path::Path;
mod store;
mod ui;

fn normalize_path(raw: &str) -> String {
    raw.trim().trim_matches('"').trim().to_string()
}

fn is_valid_game_dir(path: &str) -> bool {
    let p = Path::new(path);
    !path.is_empty() && p.exists() && p.is_dir()
}

fn prompt_valid_game_path(prompt: &str) -> String {
    loop {
        let candidate = normalize_path(&ui::input(prompt));
        if is_valid_game_dir(&candidate) {
            return candidate;
        }
        ui::show_error(&format!(
            "Invalid path or folder not found: \"{candidate}\". Please enter an existing directory."
        ));
    }
}

fn set_new_game_path(ngp: &str) {
    // Writes or overwrites path.txt with the new game path.
    if let Err(e) = fs::write("path.txt", ngp.trim()) {
        ui::show_error(&format!("Failed to write path.txt: {e}"));
    }
}

fn init_game_path() -> String {
    // Loads the game path from path.txt or prompts the user to set it.
    if Path::new("path.txt").exists() {
        let saved_path = normalize_path(&fs::read_to_string("path.txt").unwrap_or_default());
        if !is_valid_game_dir(&saved_path) {
            ui::show_error(&format!(
                "The folder configured in path.txt no longer exists or is invalid: \"{saved_path}\"."
            ));
            let new_path = prompt_valid_game_path("New game path -> ");
            set_new_game_path(&new_path);
            return new_path;
        }

        println!("[i] Current folder: {saved_path}");
        println!("[i] Do you want to change the manager's working folder (where the target game files are located)? Enter y for yes and n for no; any other answer will be treated as negative.");
        let answer = ui::input("->");
        if answer.eq_ignore_ascii_case("y") {
            let new_path = prompt_valid_game_path("New game path -> ");
            if new_path != saved_path && !store::get_mods_list().is_empty() {
                println!("[!] Warning: mods are already registered in tree/ for the previous folder.");
                println!("[!] If you switch games, the rm command may not match the files in the new folder.");
                let _ = ui::input("[i] Press Enter to continue...");
            }
            set_new_game_path(&new_path);
            return new_path;
        }
        saved_path
    } else {
        println!("[i] No game folder configured.");
        let new_path = prompt_valid_game_path("Game folder path -> ");
        set_new_game_path(&new_path);
        new_path
    }
}

fn main() {
    // Initializes the tree folder, retrieves the game path, and routes menu commands.
    let _ = fs::create_dir_all("tree");
    let game_path = init_game_path();

    loop {
        match ui::show_main().as_str() {
            "list" => {
                let mods = store::get_mods_list();
                ui::show_list(&mods);
            }
            "install" => {
                let action = ui::show_installer();
                if action == "open" {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("ZIP archive", &["zip"])
                        .pick_file()
                    {
                        let mod_path = path.to_string_lossy();
                        if let Err(e) = store::extract_to(&mod_path, &game_path) {
                            ui::show_error(&format!("Failed to extract mod: {e}"));
                        } else if let Err(e) = store::save_mod(&mod_path) {
                            ui::show_error(&format!("Failed to save mod: {e}"));
                        }
                    }
                }
            }
            "rm" => {
                let mods = store::get_mods_list();
                let target = ui::show_rm(&mods);
                if !target.is_empty() {
                    let mod_name = target
                        .parse::<usize>()
                        .ok()
                        .and_then(|i| i.checked_sub(1))
                        .and_then(|idx| mods.get(idx))
                        .map(|s| s.as_str())
                        .unwrap_or(&target);

                    if !mods.iter().any(|m| m == mod_name) {
                        ui::show_error(&format!("Mod not found: \"{mod_name}\""));
                    } else {
                        let manifest_path = format!("tree/{mod_name}.json");
                        if let Err(e) = store::delete_mod(&manifest_path, &game_path) {
                            ui::show_error(&format!("Failed to delete mod: {e}"));
                        }
                    }
                }
            }
            _ => ui::show_error("Invalid input"),
        }
    }
}