use std::path::Path;

pub fn install_ue5_tools() {
    if !ue_installed() {
        println!("error:404 UE4 or UE5");
        return;
    }

    println!("Unreal Engine знайдено. Встановлюємо інструменти UE5...");
    // Тут можна викликати CLI UE5 для встановлення інструментів
    println!("Установка інструментів завершена!");
}

fn ue_installed() -> bool {
    let paths = vec![
        "C:\\Program Files\\Epic Games\\UE_5.0",
        "C:\\Program Files\\Epic Games\\UE_5.1",
        "C:\\Program Files\\Epic Games\\UE_4.27",
        "/Applications/UE_5.0.app",
    ];

    for path in paths {
        if Path::new(path).exists() {
            return true;
        }
    }
    false
}
