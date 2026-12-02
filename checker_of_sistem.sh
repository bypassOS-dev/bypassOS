#!/bin/bash
print_num() {
    clean
    echo "[$1/20] Please wait...."
}
# Check browser's cache
print_num 1
output1=$(find /home /root -maxdepth 4 \( -name "mozilla" -o -name "chromium" -o -name "google-chrome" -o -name "BraveSoftware" -o -name "TelegramDesktop" -o -name "discord" -o -name "Code"\) 2>/dev/null)

# Check history
print_num 2
output2=$(find /home /root -maxdepth 2 \( -name "*_history" -o -name ".viminfo" -o -name ".lesshst" -o -name ".wget-hsts" \) 2>/dev/null)

# recently files, cliphist etc
print_num 3
output3=$(find /home /root -maxdepth 4 \( -name "recently-used*" -o -name "bookmarks" -o -name "cliphist" -o -name "klipper" -o -name "copyq" -o -name "gpaste" -o -name "thumbnails" -o -name ".thumbnails" \) 2>/dev/null)

print_num 4
output4=$(find /var/log /home /root -maxdepth 3 -type f \( -name "*.log" -o -name "*.log.*" -o -name "*.gz" -o -name ".xsession-errors*" -o -name "btmp" -o -name "wtmp" -o -name "lastlog" \) ! -size 0 2>/dev/null)

print_num 5
output5=$(sudo find /home /root /etc/NetworkManager/system-connections /var/lib/bluetooth -maxdepth 4 \( -name ".ssh" -o -name ".gnupg" -o -name ".git-credentials" -o -name ".netrc" -o -name ".npmrc" -o -name ".pypirc" -o -name "keyrings" -o -name "gh" -o -name ".aws" -o -name "*.nmconnection" \) 2>/dev/null)

print_num 6
output6=$(ls -la /etc/machine-id /var/lib/dbus/machine-id /var/lib/systemd/random-seed /etc/ssh/ssh_host_* 2>/dev/null; head -n 50 /etc/hostname /etc/hosts /etc/fstab /etc/crypttab /etc/initramfs-tools/conf.d/resume 2>/dev/null)

print_num 7
output7=$(grep -E ':[0-9]{4}:' /etc/passwd; sudo ls -la /etc/sudoers.d/ /etc/apt/auth.conf.d/ 2>/dev/null; head -n 50 /etc/apt/sources.list /etc/apt/sources.list.d/* 2>/dev/null)

print_num 8
output8=$(find /home /root /opt /usr/local -maxdepth 4 \( -name ".git" -o -name "__pycache__" \) 2>/dev/null; ls -la /var/cache/apt/archives/*.deb /var/lib/apt/lists/* 2>/dev/null | head -n 20)

print_num 9
output9=$(grep -rIlP '[А-Яа-яЁё]' /etc /home /root /usr/local 2>/dev/null | head -n 40)

for output in output{1,2,3,4,5,6,7,8,9}; do
    if [[ -n "$output" ]]; then
        echo "Warning: $output"
    fi
done
