use std::fs;
use std::io;

pub fn repleace_str(path: &str, need_num: i32, need_str: &str) -> io::Result<()>{
    let content = fs::read_to_string(path)?;
    let mut replaced = false;

    let updated = content
        .lines()
        .map(|line| {
            if !replaced {
                let num_prefix: String = line
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();

                if let Ok(num_from_file) = num_prefix.trim().parse::<i32>() {
                    if num_from_file == need_num {
                        replaced = true;
                        return need_str;
                    }
                }
            }
            line
        })
        .collect::<Vec<&str>>()
        .join("\n");
        
    let final_output = if content.ends_with("\n") {
        format!("{updated}\n")
    } else {
        updated
    };

    fs::write(path, final_output)
}



use crate::options::useful_fn_4_options::check_remove_db::check_removing_db;
use crate::usefull_fun::error_output::error_output;
use std::io::Write;

pub fn main_logic(
    archive_path: String, 
    target_url: &String, 
    second_args: &String,
    version: &String,
    is_utility_downloaded: bool,
    number: i32,
    path: &std::path::Path
    ) 
    {
    match ureq::get(target_url).call() {
        Ok(response) => {
            let mut file = std::fs::File::create(&archive_path).expect("Failed to create temp file");
            std::io::copy(&mut response.into_reader(), &mut file).expect("Failed to download");

            println!("[INFO] check database for removing package...");
            let del_path = "/var/lib/bps/name_utility_for_remove";
            check_removing_db(del_path);

            let list_output = std::process::Command::new("tar")
                .args(["-tzf", &archive_path])
                .output()
                .expect("Failed to list archive");

            println!("[INFO] Extracting archive to system...");
            let status = std::process::Command::new("tar")
                .args(["-xzf", &archive_path, "-C", "/"])
                .status()
                .expect("Extract Error");

            let _ = std::fs::remove_file(&archive_path);

            if status.success() {
                println!("[INFO] Update file '/var/lib/bps/name_utility_for_remove'...");
                let finish_writing = format!("\n----------{}----------", second_args);

                let mut out_file = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open("/var/lib/bps/name_utility_for_remove")
                    .unwrap();

                let mut need_delete: bool = true;
                if let Err(err) = writeln!(out_file, "{}", finish_writing) {
                    need_delete = false;
                    println!("[WARNING] We couldn't write information about package in data base so you won't remove it later! \nError: {err}")
                };

                if need_delete {
                    let raw_list = String::from_utf8_lossy(&list_output.stdout);

                    for line in raw_list.lines() {
                        if line.ends_with('/') {
                            continue;
                        }

                        let clean = line.strip_prefix('.').unwrap_or(line);
                        let full_path = if clean.starts_with('/') {
                            clean.to_string()
                        } else {
                            format!("/{}", clean)
                        };

                        if let Err(err) = writeln!(out_file, "{}", full_path) {
                            println!("[WARNING] We couldn't write information about package in data base so you won't remove it later! \nError: {err}")
                        };
                    }
                }
                

                println!("[OK] Package {} successfully installed!", second_args);
                if let Some(path) = path.to_str() {
                    if is_utility_downloaded {
                        let need_str = format!("{number}. {second_args} ---> {version}");
                        if let Ok(_) = repleace_str(path, number, &need_str) {};
                    } else {
                        let need_str = format!("{number}. {second_args} ---> {version}");
                        if let Ok(mut file) = std::fs::File::options()
                            .append(true)
                            .create(true)
                            .open(path) {
                                let _ = writeln!(file, "{need_str}");
                            }
                    }
                }
            }

            },
        Err(_) => {
            error_output("We were unable to download file.\nMaybe you don't have internet?");
        }
    }
}