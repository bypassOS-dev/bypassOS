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





// Err(()) = fatal error (failed to read config); non-fatal step errors are pushed to vector_of_errors
pub async fn clear(vector_of_errors: &mut Vec<Vec<String>>) -> Result<(), ()>{
    let file_to_string = match tokio::fs::read_to_string(PATH).await {
        Ok(res) => res,
        Err(err) => {
            let mut error = Vec::new();
            let err = format!("Error: {err}");
            error.push(err);
            vector_of_errors.push(error);
            return Err(());
        },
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
    // ======== MAC-address =========
    if let Some(true) = for_mac {
        let script_path = "/usr/local/bin/set_mutable_mac.sh";

        if std::path::Path::new(script_path).exists() {
            let bash_result = tokio::process::Command::new("sudo")
                .arg(script_path)
                .status()
                .await;

            match bash_result {
                Ok(status) if !status.success() => {
                    errors_mac.push(format!("Script {script_path} failed with status: {status}"));
                }
                Err(err) => {
                    errors_mac.push(format!("Running error file {script_path}: {err}"));
                }
                _ => {}
            }
        } else {
            let error_output = format!(
                r#"File {script_path} wasn't found!
Paste these commands in terminal and enter your sudo-password:

sudo tee {script_path} > /dev/null << 'EOF'
#!/bin/bash
set -euo pipefail

mkdir -p /etc/NetworkManager/conf.d
cat << 'INNER' > /etc/NetworkManager/conf.d/99-mac-randomization.conf
[device]
wifi.scan-rand-mac-address=yes

[connection]
wifi.cloned-mac-address=random
ethernet.cloned-mac-address=random
INNER

systemctl restart NetworkManager
EOF

sudo chown root:root {script_path}
sudo chmod 755 {script_path}
echo "ALL ALL=(root) NOPASSWD: {script_path}" | sudo tee /etc/sudoers.d/bypass-mac > /dev/null
sudo chmod 440 /etc/sudoers.d/bypass-mac

And then try again!"#
            );
            errors_mac.push(error_output);
        }
    }
    // ======== Clear browser's data ========
    if let Some(res) = browser_data {
        if res {
            // ====== Stop firefox's process =======
            let _ = tokio::process::Command::new("pkill")
                .args(["-9", "-f", "firefox"])
                .status()
                .await;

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

    if !errors_mac.is_empty() {
        vector_of_errors.push(errors_mac);
    }
    if !browsers_errors.is_empty() {
        vector_of_errors.push(browsers_errors);
    }
    
    Ok(())
}