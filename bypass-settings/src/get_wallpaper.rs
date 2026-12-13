use std::{env, fs, process::Output};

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
use tokio::process::Command;

// sudo chmod 777 /usr/share/backgrounds
pub async fn change_wallpaper(path: &str) -> (&str, Option<Output>) {
    let Ok(meta) = tokio::fs::metadata(path).await else {
        return ("Failed to read file metadata", None);
    };

    let mb = meta.len() as f64 / 1_048_576.0;
    let cmd = if mb < 20.0 { "cp" } else { "mv" };

    let Ok(output) = Command::new(cmd)
        .arg(path)
        .arg("/usr/share/backgrounds/")
        .output()
        .await
    else {
        return ("Failed to execute command", None);
    };

    if !output.status.success() {
        return ("Command executed with an error", Some(output));
    }

    let path_1 = path.split("/").last();
    let Some(file_name) = path_1 else {
        return ("We couldn't got file name", None)
    };

    let home = env::var("HOME").unwrap_or_default();
    let path_to_config_file = format!("{}/.config/wayfire.ini", home);
    let new_path = format!("/usr/share/backgrounds/{}", file_name);

    let sed_cmd = format!(
        r#"/^[[:space:]]*swaybg[[:space:]]*=/c\swaybg = swaybg -i "{}""#,
        new_path
    );

    let Ok(output) = Command::new("sed")
        .args(["-i", &sed_cmd, &path_to_config_file])
        .output()
        .await
    else {
        return ("We couldn't run command for change file ~/.config/wayfire.ini!", None);
    };

    if !output.status.success() {
        return ("We could run 'sed' command but it ended with error: ", Some(output));
    }

    let _ = Command::new("pkill").arg("-x").arg("swaybg").output().await;

    let _ = Command::new("setsid")
        .arg("swaybg")
        .arg("-i")
        .arg(&new_path)
        .arg("-m")
        .arg("fill")
        .spawn();

    ("The wallpaper was successfully changed by new!", None)
}