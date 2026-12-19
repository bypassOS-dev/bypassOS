pub async fn get_settings() -> Option<(Option<bool>, Option<bool>)> {
    let path = "/var/bypassos-settings/variables_data.txt";

    let Ok(content) = std::fs::read_to_string(path) else {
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