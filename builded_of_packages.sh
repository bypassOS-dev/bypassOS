#!/bin/bash
set -euo pipefail

mkdir -p ~/build
cd ~/build

# ============ Lookinf for all downloaded archives ===============
archives=$(find ~/Downloads -maxdepth 1 -type f -name "*.tar.gz")

# ============== Main loop ===============
for archiv in $archives; do
    # ==== Cleaning up working directory =====
    rm -rf ~/build/tmp_extract ~/build/new_dir
    mkdir -p ~/build/tmp_extract
    mkdir -p ~/build/new_dir/usr/local/bin

    # ======= Extracting archive to workind directory =======
    tar -xf "$archiv" -C ~/build/tmp_extract

    # ======= Sorting all files inside working directory ========
    find ~/build/tmp_extract -type f -print0 | while IFS= read -r -d '' f; do
        # ======= checking: is file EXECUTABLE? (binary) ==========
        # btw: ELF - Executable and Linkable Format 
        if file -b "$f" | grep -q "^ELF .* executable\|^ELF .* pie executable"; then
            # ======= if file is binary - give permission to executable =======
            chmod +x "$f"
            # ======= Copy binary to future archive =======
            cp "$f" ~/build/new_dir/usr/local/bin/
        fi
    done

    # ====== Was added a binary??? ======
    if [ -z "$(ls -A ~/build/new_dir/usr/local/bin)" ]; then
        # If archve without binary - remove it! It's trash!
        echo "[SKIP] $archiv DOESN'T HAVE AN ELF - remove this file <3"
        rm -rf ~/build/tmp_extract ~/build/new_dir "$archiv"
        continue
    fi

    # ===== Geting binary name =====
    pkg_name=$(ls ~/build/new_dir/usr/local/bin | head -n 1)

    # ====== Compress it with right structure =======
    tar -czf "${pkg_name}-pkg.tar.gz" -C ~/build/new_dir .
    echo "[OK] Created ${pkg_name}-pkg.tar.gz | sha256: $(sha256sum "${pkg_name}-pkg.tar.gz" | awk '{print $1}')"
    
    # ====== Remove downloaded archive =======
    rm -rf "$archiv"
done

echo "=============== CHECKING BLOCK ======================"
for archiv in $archives; do
    echo ""
    echo "                     $archiv "
    tar -tzf "$archiv"
done
