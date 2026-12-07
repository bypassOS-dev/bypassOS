fn get_wallpaper() -> String{
    let output = std::process::Command::new("grep")
        .arg("-i")
        .arg("swaybg = swaybg -i")
        .arg("~/.config/wayfire.ini")
        .output()
        .expect("");
    "/".to_string()
}