pub async fn copy_to_clipboard() -> Option<String>{
    let command = r#"
set -o pipefail
CPU=$(grep -m1 'model name' /proc/cpuinfo | cut -d':' -f2 | xargs)
GPU=$(lspci | grep -iE 'vga|3d' | cut -d':' -f3 | xargs)
DRIVER=$(lspci -k | grep -EA3 'VGA|3D' | grep 'Kernel driver in use' | cut -d':' -f2 | xargs)
RAM=$(free -h | awk '/^Mem:/ {print $3 " / " $2}')
MODE=$(findmnt -n -o FSTYPE / | grep -q overlay && echo 'Live ISO' || echo 'Installed')
RENDERER=${WLR_RENDERER:-gles2}
DPI=$(pgrep -x BlindDPI >/dev/null && echo 'Running' || echo 'Stopped')
ERRORS=$(dmesg -l err,crit 2>/dev/null | tail -n 5)

printf "\n### Hardware & Session Info\n- **Mode:** %s\n- **CPU:** %s\n- **GPU:** %s (driver: %s)\n- **Renderer:** %s\n- **RAM:** %s\n- **BlindDPI:** %s\n\n<details><summary>Kernel errors (dmesg)</summary>\n\n\`\`\`\n%s\n\`\`\`\n</details>\n" \
  "$MODE" "$CPU" "$GPU" "${DRIVER:-none}" "$RENDERER" "$RAM" "$DPI" "${ERRORS:-No critical errors}" | wl-copy
"#;

    let status = tokio::process::Command::new("bash")
        .arg("-c")
        .arg(command)
        .status()
        .await;

    if let Ok(status) = status {
        if status.success() {
            return Some("Success!".to_string());
        } else {
            return None;
        }
    }
    None
}