use std::{env, fs};

pub async fn get_wallpaper() -> String {
    let path = format!("{}/.config/wayfire.ini", env::var("HOME").unwrap());
    let text = fs::read_to_string(path);

    if let Ok(text) = text {
        if let Some(line) = text.lines().find(|l| l.to_lowercase().contains("swaybg = swaybg -i")) {
            let split: Vec<&str> = line.split_whitespace().collect();
            if let Some(pos) = split.iter().position(|&x| x == "-i") {
                if let Some(path) = split.get(pos + 1) {
                    return path.to_string();
                }
            }
            return line.to_string();
        } 
        return "The file ~/.config/wayfire.ini was modified, and we couldn't find the required information!".to_string();
    }  else {
        return "File ~/.config/wayfire.ini was not found!".to_string();
    }
}