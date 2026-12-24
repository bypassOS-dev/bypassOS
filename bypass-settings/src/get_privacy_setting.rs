const PATH: &str = "/var/bypassos-settings/variables_data.txt";


pub async fn get_settings() -> Option<(Option<bool>, Option<bool>)> {
    let Ok(content) = std::fs::read_to_string(PATH) else {
        return None;
    };

    let mut mac_addres: Option<bool> = None;
    let mut browser: Option<bool> = None;
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with("mac_addres") {
            if let Some((_, mac_bool)) = line.split_once(" == ") {
                if mac_bool.trim() == "true" {
                    mac_addres = Some(true);
                } else if mac_bool.trim() == "false" {
                    mac_addres = Some(false);
                } else {
                    mac_addres = None;
                }
            }
        } else if line.starts_with("browser") {
            if let Some((_, browser_bool)) = line.split_once(" == ") {
                if browser_bool.trim() == "true" {
                    browser = Some(true);
                } else if browser_bool.trim() == "false" {
                    browser = Some(false);
                } else {
                    browser = None;
                }
            }
        } else {
            continue;
        }
    }
    
    Some((mac_addres, browser))
}


pub async fn change_file(was_in_file: bool, word: &str) {
    let old_line = format!("{word} == {was_in_file}");
    let new_line = format!("{word} == {}", !was_in_file);
    let pattern = format!("s|{}|{}|", old_line, new_line);

    let _ = tokio::process::Command::new("sed")
        .arg("-i")
        .arg(pattern)
        .arg(PATH)
        .status()
        .await;
}






pub async fn _write_in_script() -> String{
    let file_to_string = match tokio::fs::read_to_string(PATH).await {
        Ok(res) => res,
        Err(err) => return err.to_string()
    };

    // ========= Variables ==========
    let mut for_mac: Option<bool> = None;
    let mut browser_data: Option<bool> = None;

    let mut errors_mac: Vec<String> = Vec::new();
    let mut browsers_errors: Vec<String> = Vec::new();
    // ========= Loop ==========
    for line in file_to_string.lines() {
        if line.trim().starts_with("mac_addres == ") {
            let res = line.split_once(" == ");

            if let Some((_, res)) = res {
                if res.trim() == "true" {
                    for_mac = Some(true);
                } else if res.trim() == "false" {
                    for_mac = Some(false);
                } else {
                    let errors_output = format!("We couldn't parse {}", PATH);
                    errors_mac.push(errors_output);
                    for_mac = None;
                }
            } else {
                for_mac = None;
            }
        } else if line.trim().starts_with("browser == ") {
            let res = line.split_once(" == ");

            if let Some((_, res)) = res {
                if res.trim() == "true" {
                    browser_data = Some(true);
                } else if res.trim() == "false" {
                    browser_data = Some(false);
                } else {
                    browser_data = None;
                }
            } else {
                browser_data = None;
            }
        } else {
            continue;
        }
    }

    // =================== Bash script's block =====================
    // ======== MAC-addres =========
    let file_ini = 
"
[device]
wifi.scan-rand-mac-address=yes 

[connection]
wifi.cloned-mac-address=random
ethernet.cloned-mac-address=random
";
    if let Some(res) = for_mac {
        if res {
            // ========= Create a file for generate new MAC-addres ==========
            let path = "/etc/NetworkManager/conf.d/99-mac-randomization.conf";
            let res = std::fs::write(path, file_ini);
            if let Err(err) = res {
                let errors_output = format!("We couldn't wrote to {path}\nError: {err}");
                errors_mac.push(errors_output);
            }

            // ========= Run a command that is NetworkManager will see the file =========
            let bash_output = tokio::process::Command::new("systemctl")
                .arg("reload")
                .arg("NetworkManager")
                .status()
                .await;

            if let Ok(status) = bash_output {
                if !status.success() {
                    let errors_output = format!("Bash command fail. Error output: {status}");
                    errors_mac.push(errors_output);
                }
            }
            if let Err(err) = bash_output {
                let errors_output = format!("Bash command fail. Error output: {err}");
                errors_mac.push(errors_output);
            }

            // === Reload network that is your PC NOW using new MAC-addres ===
            let bash_output = tokio::process::Command::new("nmcli")
                .args(["restart", "NetworkManager"])
                .status()
                .await;

            if let Ok(status) = bash_output {
                if !status.success() {
                    let errors_output = format!("Bash command fail. Error output: {status}");
                    errors_mac.push(errors_output);
                }
            }
            if let Err(err) = bash_output {
                let errors_output = format!("Bash command fail. Error output: {err}");
                errors_mac.push(errors_output);
            }
        }
    }
    // ======== Clear browser's data ========
    if let Some(res) = browser_data {
        if res {
            // ====== Stop firefox's process =======
            let bash_output = tokio::process::Command::new("pkill")
                .args(["-9", "-f", "firefox"])
                .status()
                .await;

            if let Ok(status) = bash_output {
                if !status.success() {
                    let errors_output = format!("Bash command fail. Error output: {status}");
                    browsers_errors.push(errors_output);
                }
            } 
            if let Err(err) = bash_output {
                let errors_output = format!("Bash command fail. Error output: {err}");
                browsers_errors.push(errors_output);
            }

            // ====== Get home directory and remove firefox's data ======
            if let Ok(home) = std::env::var("HOME") {
                let browser_paths = [
                    format!("{home}/.mozilla"),
                    format!("{home}/.cache/mozilla"),
                    format!("{home}/.config/mozilla"),
                ];

                for path in browser_paths {
                    if std::path::Path::new(&path).exists() {
                        if let Err(err) = tokio::fs::remove_dir_all(&path).await {
                            browsers_errors.push(format!("Failed to delete {path}: {err}"));
                        }
                    }
                }
            }
        }
    }

    todo!()
}