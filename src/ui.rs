use std::io::{self, Write};

pub fn display_title() {
    // Displays the Cyberdeck ASCII logo in the terminal.
    let logo = r#"
               ##############               
           ######################           
        ############################        
      ############*********###########      
    ###########****:    :****###*#######    
   ######***::::*::      ::*::::****#####   
  ######**:                      :***#####  
 #######**:                      :***###### 
 #######***:                    ::***######    ██████╗██╗   ██╗██████╗ ███████╗██████╗ ██████╗ ███████╗ ██████╗██╗  ██╗
######**:::       ::*****:        ::***#####  ██╔════╝╚██╗ ██╔╝██╔══██╗██╔════╝██╔══██╗██╔══██╗██╔════╝██╔════╝██║ ██╔╝
#####**:         :*********         :***####  ██║      ╚████╔╝ ██████╔╝█████╗  ██████╔╝██║  ██║█████╗  ██║     █████╔╝ 
#####**:         :***##****         :***####  ██║       ╚██╔╝  ██╔══██╗██╔══╝  ██╔══██╗██║  ██║██╔══╝  ██║     ██╔═██╗ 
#####***:::       :******:        ::***#####  ╚██████╗   ██║   ██████╔╝███████╗██║  ██║██████╔╝███████╗╚██████╗██║  ██╗
 ######****:         :::        ::****#####    ╚═════╝   ╚═╝   ╚═════╝ ╚══════╝╚═╝  ╚═╝╚═════╝ ╚══════╝ ╚═════╝╚═╝  ╚═╝
 #######**:                      :***###### 
  ######**:                      :***#####  
   ######***:::::::      :::::::****#####   
    ######*********:    :*********######    
      ###########**********###########      
        ############*****###########        
           ######################           
               ##############               
"#;
    println!("{logo}");
}

pub fn input(prompt: &str) -> String {
    // Displays an input prompt, reads the entered line, and trims surrounding whitespace.
    print!("{}", prompt);
    io::stdout().flush().expect("[!] Failed to flush stdout");

    let mut buffer = String::new();
    io::stdin()
        .read_line(&mut buffer)
        .expect("[!] Error while reading input");

    buffer.trim().to_string()
}

pub fn clear_terminal() {
    // Clears the screen and resets the cursor to the top-left of the terminal.
    print!("\x1B[2J\x1B[3J\x1B[1;1H");
    io::stdout().flush().expect("[!] Failed to flush stdout");
}

pub fn show_main() -> String {
    // Displays the main command menu and returns the user's choice.
    clear_terminal();
    display_title();
    println!("|>> COMMAND LIST <<|");
    println!("list = display all installed mods");
    println!("install = open a file picker to install a mod (zip format)");
    println!("rm = open the mod removal interface");

    input("->")
}

pub fn show_list(modlist: &[String]) {
    // Displays the numbered list of installed mods and waits for input to exit.
    clear_terminal();
    println!("|>> INSTALLED MODS <<|");
    if modlist.is_empty() {
        println!("[i] No mods installed.");
    } else {
        for (i, mod_name) in modlist.iter().enumerate() {
            println!("{}. {}", i + 1, mod_name);
        }
    }
    println!("[i] Enter anything to exit");
    let _ = input("->");
}

pub fn show_installer() -> String {
    // Displays the mod installation screen and returns the entered action.
    clear_terminal();
    println!("|>> INSTALL A MOD <<|");
    println!("[i] To open the ZIP file picker, type << open >>; to return to the main menu, enter anything else.");
    input("->")
}

pub fn show_rm(modlist: &[String]) -> String {
    // Displays installed mods and returns the name or number of the mod to remove.
    clear_terminal();
    println!("|>> REMOVE A MOD <<|");
    if modlist.is_empty() {
        println!("[i] No mods installed.");
    } else {
        for (i, mod_name) in modlist.iter().enumerate() {
            println!("{}. {}", i + 1, mod_name);
        }
    }
    println!("[i] Enter the name/number of the mod to remove, or nothing to exit.");
    input("->")
}

pub fn show_error(message: &str) {
    // Displays an error message prefixed with [!] and pauses the terminal.
    println!("[!] {message}");
    let _ = input("[i] Press Enter to continue...");
}