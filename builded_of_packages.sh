#!/bin/bash
set -euo pipefail

mkdir -p ~/build
cd ~/build

archives=$(find ~/Downloads -maxdepth 1 -type f -name "*.tar.gz")

num=1
for archiv in $archives; do
    mkdir -p ~/build/tmp_extract
    mkdir -p ~/build/"new_dir${num}"/usr/local/bin

    tar -xf "$archiv" -C ~/build/tmp_extract
    rm -f "$archiv"

    find ~/build/tmp_extract -type f -print0 | while IFS= read -r -d '' f; do
        if file -b "$f" | grep -q "^ELF .* executable\|^ELF .* pie executable"; then
            chmod +x "$f"
            cp "$f" ~/build/"new_dir${num}"/usr/local/bin
        fi
    done

    tar -czf "new_pkg${num}.tar.gz" -C ~/build/"new_dir${num}" .
    rm -rf ~/build/tmp_extract ~/build/"new_dir${num}"

    ((num++))
done
