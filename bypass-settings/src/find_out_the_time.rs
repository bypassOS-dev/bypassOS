pub async fn find_out_the_time() -> (i32, String){
    let output = std::process::Command::new("date")
        .output()
        .expect("failed to execute nmcli");
    
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        (0, stdout)
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        (1, stderr)
    }
}