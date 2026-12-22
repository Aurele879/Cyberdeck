use std::fs;

mod store;
mod ui;

fn main() {
    let _ = fs::create_dir_all("tree");
    loop {
    ui::clear_terminal();
    ui::display_title();
    let prompt = ui::display_prompt();
    println!("{prompt}"); 
    }
}