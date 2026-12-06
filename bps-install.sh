#!/bin/bash
set -euo pipefail   # Stop script if that throws any errors

print_banner() {
    clear
    echo "================================================================================="
    echo "                           BypassOS 0.1 Installer                                "
    echo "================================================================================="
    echo -e "\n\n"
}

# Check: Is unstaller runned as root? Else stop install!
if [ "$(id -u)" -ne 0 ]; then
    echo "Error: Please run this installer as root!"
    exit 1
fi

# User could have Legacy-BIOS instead of UEFI, so check it:
if [ ! -d /sys/firmware/efi ]; then
    echo "Error: System is not booted in UEFI mode!"
    exit 1
fi

print_banner

# List of depends: 
REQUIRED_TOOLS=(parted mkfs.fat mkfs.ext4 tar chroot blkid lsblk partprobe udevadm mountpoint findmnt awk openssl)

have_error=0
for tool in "${REQUIRED_TOOLS[@]}"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "Error: Required utility '$tool' is not found!"
        have_error=1
    fi
done

if (( have_error ))  then
    exit 1
fi


echo "Available disks in the system:"                                                  # Output will lock that:
echo "---------------------------------------------------------"                      #  NAME       SIZE     MODEL                   TRAN   TYPE
lsblk -dp -o NAME,SIZE,MODEL,TRAN,TYPE | awk 'NR==1 || $NF=="disk"'                   #  /dev/sda   119.2G   COOL_DISK 128GB         sata   disk
echo "---------------------------------------------------------"                      #  /dev/sdb   111.8G   ALSO_COOL_DISK          sata   disk
echo ""
echo ""
echo "" 
echo "                         Now you must select disk                     "
echo "                              But BE CAREFUL:                         "
echo "                    ALL DATA ON THE DISK WILL BE ERASED               "
echo "                                                                      "
echo "                                                                      "
echo ""
echo ""
read -r -p "Choose the target disk from output above (e.g., /dev/sdb): " TARGET_DISK

if [ -z "$TARGET_DISK" ]; then 
    echo -e "\n\n"
    echo "You didn't enter anything. Exiting."
    exit 1
fi

if [ ! -b "$TARGET_DISK" ]; then
    echo -e "\n\n"
    echo "Error: '$TARGET_DISK' isn't disk! Next time choose DISK!"
    exit 1
fi

DISK_TYPE=$(lsblk -dno TYPE "$TARGET_DISK" 2>/dev/null || true)
if [ "$DISK_TYPE" != "disk" ]; then
    echo "Error: '$TARGET_DISK' is type '$DISK_TYPE', not a whole disk!"
    exit 1
fi

if lsblk -no MOUNTPOINT "$TARGET_DISK" | grep -qv '^$'; then
    echo -e "\n\n"
    echo "Error: Disk '$TARGET_DISK' or one of its partitions is currently mounted or used as swap!"
    exit 1
fi

if lsblk -no TYPE "$TARGET_DISK" | grep -qE '^(lvm|crypt|raid[0-9]*|md|dm|mpath)$'; then
    echo -e "\n\n"
    echo "Error: Disk '$TARGET_DISK' contains active LVM, RAID, or encrypted volumes!"
    exit 1
fi


echo -e "\n\nSelected disk: $TARGET_DISK"
read -r -p "Press Enter to start formatting and installing, or Ctrl+C to CANCEL..."



clear
echo ""
echo "!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"
echo "!!!                            FINAL WARNING                              !!!"
echo "!!!                                                                       !!!"
echo "!!!  You have selected disk: $TARGET_DISK                                 !!!"
echo "!!!  ALL DATA ON THIS DISK WILL BE PERMANENTLY DESTROYED.                 !!!"
echo "!!!                                                                       !!!"
echo "!!!  If you are sure, type 'YES' (in uppercase) and press Enter.          !!!"
echo "!!!  To cancel, press Ctrl+C.                                             !!!"
echo "!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"
echo ""

read -r -p "Type 'YES' to continue: " CONFIRM

if [ "$CONFIRM" != "YES" ]; then
    echo "Installation cancelled by user."
    exit 1
fi


print_banner
echo "   * Create a new partition table in GPT format..."

parted -s "$TARGET_DISK" mklabel gpt || {
    echo "Error: Failed to create GPT partition table on $TARGET_DISK!"
    exit 1
}





print_banner
echo "   * Create first partition with size 512MiB..."

parted -s "$TARGET_DISK" mkpart ESP fat32 1MiB 513MiB || {
    echo "Error: Failed to create EFI partition on $TARGET_DISK!"
    exit 1
}




print_banner
echo "   * Set ESP-flag..."
parted -s "$TARGET_DISK" set 1 esp on || {
    echo "Error: Failed to set ESP flag on partition 1 of $TARGET_DISK!"
    exit 1
}




print_banner
echo "   * Create second partition..."

parted -s "$TARGET_DISK" mkpart root ext4 513MiB 100% || {
    echo "Error: Failed to create root partition on $TARGET_DISK!"
    exit 1
}




print_banner
echo "    * Waiting for Linux to update the files..."

partprobe "$TARGET_DISK" || true
udevadm settle




print_banner
echo "   * Matching the created partitions..."
mapfile -t PARTS < <(lsblk -lnpo NAME,TYPE "$TARGET_DISK" | awk '$2=="part" {print $1}')
PART_EFI="${PARTS[0]:-}"
PART_ROOT="${PARTS[1]:-}"

if [ ! -b "$PART_EFI" ] || [ ! -b "$PART_ROOT" ]; then
    echo "Error: Failed to detect created partitions on $TARGET_DISK!"
    exit 1
fi




print_banner
echo "   * Formatting partitions..."

mkfs.fat -F32 "$PART_EFI" || {
    echo "Error: Failed to format EFI partition $PART_EFI!"
    exit 1
}

mkfs.ext4 -F "$PART_ROOT" || {
    echo "Error: Failed to format root partition $PART_ROOT!"
    exit 1
}


print_banner
echo "   * Mounting partitions..."

TARGET=$(mktemp -d)   # Create disposable diredtory
cleanup() {
    local exit_code=$?

    if mountpoint -q "$TARGET" 2>/dev/null; then
        umount -R "$TARGET" 2>/dev/null || true
    fi
    rmdir "$TARGET" 2>/dev/null || true

    if [ "$exit_code" -ne 0 ]; then
        echo "Installation aborted (exit code: $exit_code)."
    fi

}

trap cleanup EXIT
trap 'exit 130' INT TERM


mount "$PART_ROOT" "$TARGET" || {
    echo "Error: Failed to mount root partition $PART_ROOT!"
    exit 1
}

mkdir -p "$TARGET/boot/efi" || {
    echo "Error: Failed to create $TARGET/boot/efi directory!"
    exit 1
}

mount "$PART_EFI" "$TARGET/boot/efi" || {
    echo "Error: Failed to mount EFI partition $PART_EFI!"
    exit 1
}



print_banner
echo "   * Copying system files (this may take a few minutes)..."

for dir in bin boot etc lib lib64 opt root sbin srv usr var; do
    if [ -e "/$dir" ]; then
        cp -a "/$dir" "$TARGET/" || {
            echo "Error: Failed to copy /$dir!"
            exit 1
        }
    fi
done
mkdir -p "$TARGET"/{dev,proc,sys,run,tmp,mnt,media,home}
chmod 1777 "$TARGET/tmp"


if [ ! -d "$TARGET/etc" ] || [ ! -d "$TARGET/usr" ]; then
    echo "Error: System copy is incomplete!"
    exit 1
fi

if ! { compgen -G "$TARGET/boot/vmlinuz*" || \
       compgen -G "$TARGET/boot/vmlinux*" || \
       compgen -G "$TARGET/boot/bzImage*"; } >/dev/null; then
    echo "Error: No kernel found in $TARGET/boot — copy failed!"
    exit 1
fi


print_banner
echo "   * Generating fstab (disk table)..."

UUID_ROOT=$(blkid -s UUID -o value "$PART_ROOT")
UUID_EFI=$(blkid -s UUID -o value "$PART_EFI")

if [ -z "$UUID_ROOT" ] || [ -z "$UUID_EFI" ]; then
    echo "Error: Failed to get UUID for $PART_ROOT or $PART_EFI!"
    exit 1
fi

print_banner
echo "   * Writing to fstab..."

cat > "$TARGET/etc/fstab" <<EOF
UUID=$UUID_ROOT / ext4 defaults 0 1
UUID=$UUID_EFI /boot/efi vfat umask=0077 0 1
EOF

print_banner
echo "   * Create an empty system directory for future 'chroot' and system work..."
mkdir -p "$TARGET"/{proc,sys,dev,run,tmp,mnt,media,home}
chmod 1777 "$TARGET/tmp"


print_banner
echo "   * Preparing chroot environment..."


mount --rbind /dev "$TARGET/dev"
mount --make-rslave "$TARGET/dev"

mount --rbind /sys "$TARGET/sys"
mount --make-rslave "$TARGET/sys"

mount --rbind /run "$TARGET/run"
mount --make-rslave "$TARGET/run"

mount -t proc /proc "$TARGET/proc"

print_banner
echo "   * Installing GRUB and creating user..."

CHROOT_PATH="PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"

for tool in grub-install grub-mkconfig useradd passwd; do
    if ! chroot "$TARGET" /usr/bin/env "$CHROOT_PATH" /bin/bash -c "command -v $tool >/dev/null 2>&1"; then
        echo "Error: Required tool '$tool' is missing inside target system!"
        exit 1
    fi
done

chroot "$TARGET" /usr/bin/env "$CHROOT_PATH" /bin/bash -c \
  "grub-install --target=x86_64-efi --efi-directory=/boot/efi --bootloader-id=BypassOS" || {
    echo "Error: grub-install failed!"
    exit 1
}
chroot "$TARGET" /usr/bin/env "$CHROOT_PATH" /bin/bash -c \
  "grub-install --target=x86_64-efi --efi-directory=/boot/efi --bootloader-id=BypassOS --no-nvram --removable" || true

mkdir -p "$TARGET/etc/skel"
cp -a /home/bypassos/.config /home/bypassos/.bashrc /home/bypassos/.bash_profile "$TARGET/etc/skel/" 2>/dev/null || true

if [ -f "$TARGET/etc/default/grub" ]; then
    grep -q "nvidia-drm.modeset=1" "$TARGET/etc/default/grub" || \
        sed -i 's/GRUB_CMDLINE_LINUX_DEFAULT="/GRUB_CMDLINE_LINUX_DEFAULT="nvidia-drm.modeset=1 /' "$TARGET/etc/default/grub"
fi

chroot "$TARGET" /usr/bin/env "$CHROOT_PATH" systemctl enable seatd 2>/dev/null || true
chroot "$TARGET" /usr/bin/env "$CHROOT_PATH" grub-mkconfig -o /boot/grub/grub.cfg || {
    echo "Error: grub-mkconfig failed!"
    exit 1
}

chroot "$TARGET" /usr/bin/env "$CHROOT_PATH" userdel -r bypassos 2>/dev/null || true
chroot "$TARGET" /usr/bin/env "$CHROOT_PATH" id user >/dev/null 2>&1 || \
    chroot "$TARGET" /usr/bin/env "$CHROOT_PATH" useradd -m -s /bin/bash user
for grp in video render input audio storage network wheel _seatd seat; do
    chroot "$TARGET" /usr/bin/env "$CHROOT_PATH" usermod -aG "$grp" user 2>/dev/null || true
done


mkdir -p "$TARGET/etc/sudoers.d"
echo "user ALL=(ALL:ALL) ALL" > "$TARGET/etc/sudoers.d/10-user"
chmod 440 "$TARGET/etc/sudoers.d/10-user"
rm -f "$TARGET/etc/sudoers.d/99-live-nopasswd"
sed -i 's/bypassos/user/g' "$TARGET/etc/systemd/system/getty@tty1.service.d/"* 2>/dev/null || true

print_banner
echo "========================================="
echo " Please set a password for user 'user'   "
echo "========================================="
echo ""
echo ""

while true; do
    read -rsp "New password: " P1; echo ""
    read -rsp "Retype password: " P2; echo ""
    if [ -n "$P1" ] && [ "$P1" = "$P2" ]; then
        HASH=$(openssl passwd -6 "$P1")
        sed -i "s|^user:[^:]*:|user:${HASH}:|" "$TARGET/etc/shadow"
        unset P1 P2 HASH
        break
    fi
    echo "Passwords do not match or empty. Try again."
done


clear
print_banner
echo ""
echo "* Finishing up..."

sync
umount -R "$TARGET"
rmdir "$TARGET"

clear
echo ""
echo ""
echo "                                           INSTALLATION COMPLETE!                                 "
echo "                             You can now reboot and remove the installation media.  "
echo ""
echo "                                         Thank you for your trust"
echo "                                  ⠀⠀⠀⠀⠀⠀⢀⣀⣀⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣀⣀⡀⣀⠀⠀⠀⠀⠀⠀"
echo "                                  ⠀⠀⢀⣤⣶⡿⡿⡛⣟⡻⡿⣷⣦⣀⠀⠀⠀⠀⠀⣀⣴⣾⠿⡟⡛⡛⡿⣿⣶⣄⡂⠀⠀"
echo "                                  ⠀⣰⣾⡿⢫⣊⣎⣍⣡⡩⢵⣉⡙⢿⣧⡄⠀⣠⣾⡿⢋⣙⡏⢃⡙⡇⡁⡋⣙⢿⣷⡄⠀"
echo "                                  ⢠⣿⣿⡽⣟⣿⣻⣛⣧⣿⣭⣷⣻⣯⣿⣿⣴⣿⣿⣳⢯⣏⡿⣭⣟⣿⣹⣟⣻⣧⢿⣿⡄"
echo "                                  ⣿⣿⣿⣹⣿⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣾⣷⣿⣷⣿⣾⣿⣿"
echo "                                  ⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿"
echo "                                  ⢹⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡏"
echo "                                  ⠈⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠁"
echo "                                  ⠀⠘⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠃⠀"
echo "                                  ⠀⠀⠘⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠃⠀⠀"
echo "                                  ⠀⠀ ⠈⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡟⠁⠀⠀⠀"
echo "                                  ⠀⠀⠀⠀⠀⠙⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠋⠀⠀⠀⠀⠀"
echo "                                  ⠀⠀ ⠀⠀⠀⠈⠻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠟⠁⠀⠀⠀⠀⠀⠀"
echo "                                  ⠀⠀⠀⠀⠀⠀⠀⠀⠈⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠁⠀⠀⠀⠀⠀⠀⠀⠀"
echo "                                  ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠹⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠟⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀"
echo "                                  ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠻⣿⣿⣿⣿⣿⣿⣿⠟⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀"
echo "                                  ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠻⣿⣿⣿⠟⠁ ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀"
echo "                                  ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠛⠁⠀⠀⠀⠀⠀⠀ ⠀⠀⠀⠀⠀⠀⠀⠀"
