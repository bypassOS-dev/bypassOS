pub async fn wifi() -> (i32, String){
    let output = std::process::Command::new("bash")
        .arg("nmcli device wifi list")
        .output()
        .expect("");
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        (0, stdout)
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        (1, stderr)
    }
}