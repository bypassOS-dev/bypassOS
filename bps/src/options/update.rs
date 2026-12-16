use crate::usefull_fun::error_output::error_output;
use std::process::Command;

pub fn update_package() {
    let url = "https://raw.githubusercontent.com/bypassOS-dev/storage_bypassOS/refs/heads/main/update.sh";
    println!("[INFO] Downloading update-file...");

    if let Err(_) = std::fs::create_dir_all("/var/bps/version/") {
        println!("[Warning] Directory /var/bps/version/ not found. It wasn't created and but ur OS will get ALL UPDATES.")
    };
    let file_str = "/var/bps/version/version.txt";
    let path = std::path::Path::new(file_str).exists();

    if !path {
        if let Ok(_) = std::fs::write(file_str, "000") {
            println!("[Warning] File {file_str} not found. It was created but ur OS will install ALL UPDATES. If it's ur first run of 'sudo bps update' then just forget it :)")
        } else {
            println!("[Warning] File {file_str} not found and we couldn't create it")
        };
    }
    match ureq::get(url).call() {
        Ok(response) => {
            let text = response.into_string().expect("We can't read .sh file");

            let error = Command::new("bash")
                .arg("-c")
                .arg(&text)
                .status()
                .expect("We couldn't run sh");

            if !error.success() {
                println!("Script downloaded from server failed. Full log:");
                println!("{:?}", error);
            } else {
                println!("Success!");
            }
        },
        Err(_) => {
            error_output("We were unable to download file.\nMaybe you don't have internet?");
        }
    }
}