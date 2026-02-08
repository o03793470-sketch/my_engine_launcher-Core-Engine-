use std::io::{self, Write};
mod core_engine;
mod editor;
mod ue_tools;

pub fn run_shell() {
    loop {
        print!("Shell> ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();
        let command = command.trim();

        match command {
            "creation myEngine" => {
                println!("Створюємо Core Engine...");
                core_engine::install_core_engine();
                println!("Виберіть спосіб відкриття (Editor/Shell)...");
                editor::open_editor();
            }
            "@UE5_Install_tools" => {
                ue_tools::install_ue5_tools();
            }
            "exit" => {
                println!("Вихід із Shell...");
                break;
            }
            _ => println!("Невідома команда: {}", command),
        }
    }
}
