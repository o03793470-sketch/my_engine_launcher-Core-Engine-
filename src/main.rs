mod shell;
mod editor;
mod core_engine;
mod ue_tools;

use shell::run_shell;

fn main() {
    println!("Запуск My Engine Launcher...");
    run_shell();
}
