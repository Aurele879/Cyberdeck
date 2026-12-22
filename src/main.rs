use std::fs;

mod store;
mod cli;

fn main() {
    let _ = fs::create_dir_all("tree");
    loop {
    cli::clear_terminal();
    cli::display_title();
    let prompt = cli::display_prompt();
    println!("{prompt}"); 
    }
}