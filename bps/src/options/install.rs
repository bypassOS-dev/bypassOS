use crate::usefull_fun::{error_output::error_output, help_functions::main_logic};
use crate::json_parser::get_arr_of_vers;
use crate::options::useful_fn_4_options::check_db::check_database;
 
pub fn install_package(args: Vec<String>) {
    let Some(second_args) = args.get(2) else {
        error_output("You don't enter utility name!");
    };

    if second_args.len() < 2 {
        error_output("The utility name cannot be shorter than 1 characters!");
    }

    let url = "https://raw.githubusercontent.com/bypassOS-dev/storage_bypassOS/refs/heads/main/storage.json";
    println!("[INFO] Downloading file with supported utilites...");
    match ureq::get(url).call() {
        Ok(response) => {
            let Ok(data_to_text) = response.into_string() else {
                error_output("Data from server is invalid and we couldn't parse it, sorry.");
            };

            let Some(json) = get_arr_of_vers(&data_to_text) else {
                error_output("Data from server is invalid and we couldn't parse it to json, sorry.");
            };

            let Some(data_about_util) = json.get(second_args) else {
                error_output("Data was damaget and we couldn't get information about package");
            };

            let Some(version) = data_about_util.get(0) else {
                error_output("Data was damaget and we couldn't get information about package");
            };

            // ======================= CONST ============================
            let path = std::path::Path::new("/var/lib/bps/installed_utility.txt");
            // ==========================================================
            if !path.exists() {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }

                if let Err(_) = std::fs::File::create(path) {
                    error_output("We couldn't find and create file 'installed_utility.txt'!\nTry to create file yourself inside '/var/lib/bps/'");
                };
            }
            // ======================= DEPENDS ===========================
            let Some(depends) = data_about_util.get(2) else {
                error_output("Data was damaged and we couldn't get information about package");
            };

            if !depends.is_empty() {
                let utilities: Vec<&str> = depends
                    .split(",")
                    .map(|s| s.trim())
                    .filter(|&s| !s.is_empty()) // Better check it 2 times
                    .collect();

                for util in utilities {
                    let Some(data_about_dep) = json.get(util) else {
                        error_output("Data was damaget and we couldn't get information about package");
                    };

                    let Some(version) = data_about_dep.get(0) else {
                        error_output("Data was damaget and we couldn't get information about package");
                    };

                    let (is_utility_downloaded, number) = check_database(path, &util.to_string(), data_about_dep); 

                    if is_utility_downloaded {
                        println!("[INFO] Dependency '{}' is already installed.", util);
                        continue;
                    }
                    if let Some(target_url) = data_about_dep.get(1) {
                        let archive_path = format!("/tmp/{}", util);
                        main_logic(archive_path, target_url, &util.to_string(), version, is_utility_downloaded, number, path);
                    }
                }
            }
            // ===========================================================
            // Here we just check: Is utility inside user's database?
            // If we found utility then "is_utility_downloaded" == true and number == the line on which the utility is located
            // If utility don't downloaded then "is_utility_downloaded" == false and number == amont of ALL LINES!
            println!("[INFO] Checking local database...");
            let (is_utility_downloaded, number) = check_database(path, &second_args, data_about_util); 

            // Just Check for prety output
            if !is_utility_downloaded {
                println!("[INFO] Package not found. Downloading...");
            } else {
                println!("[INFO] Package found, but new version is available. So remove old version...");
                crate::options::remove::remove(&args);
                println!("[INFO] Downloading new version...")
            }

            if let Some(target_url) = data_about_util.get(1) {
                let archive_path = format!("/tmp/{}", second_args);

                main_logic(archive_path, target_url, second_args, version, is_utility_downloaded, number, path);
            }
        },
        Err(_) => {
            error_output("We were unable to download file.\nMaybe you don't have internet?");
        }
    }
}