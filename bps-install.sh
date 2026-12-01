#!/bin/bash

print_banner() {
    clear
    echo "================================================================================="
    echo "                           BypassOS 0.1 Installer                                "
    echo "================================================================================="
    echo ""
    echo ""
    echo ""
    echo ""
}

print_banner

# First bug: We did't check all utility at once!
# Rigth way:  
REQUIRED_TOOLS=(parted mkfs.fat mkfs.ext4 tar chroot blkid lsblk partprobe udevadm mountpoint findmnt awk passwd)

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

# Second error: bad output
# This way better:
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
    echo ""
    echo ""
    echo ""
    echo "You didn't enter anything. Exiting."
    exit 1
fi

if [ ! -b "$TARGET_DISK" ]; then
    echo ""
    echo ""
    echo ""
    echo "Error: '$TARGET_DISK' isn't disk! Next time choose DISK!"
    exit 1
fi

if lsblk -no MOUNTPOINT "$TARGET_DISK" | grep -qv '^$'; then
    echo ""
    echo ""
    echo ""
    echo "Error: Disk '$TARGET_DISK' or one of its partitions is currently mounted or used as swap!"
    exit 1
fi

if lsblk -no TYPE "$TARGET_DISK" | grep -qE '^(lvm|crypt|raid|md)$'; then
    echo ""
    echo ""
    echo ""
    echo "Error: Disk '$TARGET_DISK' contains active LVM, RAID, or encrypted volumes!"
    exit 1
fi




echo ""
echo ""
echo "Selected disk: $TARGET_DISK"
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


mkdir -p /mnt/boot/efi
mount "$PART_EFI" /mnt/boot/efi


clear
my_fun
echo ""
echo "* Copying system files. This takes a few minutes..."

tar -cf - --exclude=/proc --exclude=/sys --exclude=/dev --exclude=/run --exclude=/tmp --exclude=/mnt --exclude=/lost+found --exclude=/home / | tar -C /mnt -xpf -


clear
my_fun
echo ""
echo "* Generating fstab (disk table)..."

UUID_ROOT=$(blkid -s UUID -o value "$PART_ROOT")
UUID_EFI=$(blkid -s UUID -o value "$PART_EFI")

cat > /mnt/etc/fstab <<EOF
UUID=$UUID_ROOT / ext4 defaults 0 1
UUID=$UUID_EFI /boot/efi vfat umask=0077 0 1
EOF


clear
my_fun
echo ""
echo "* Preparing chroot environment..."

mkdir -p /mnt/dev /mnt/proc /mnt/sys

mount --bind /dev /mnt/dev
mount --bind /proc /mnt/proc
mount --bind /sys /mnt/sys

echo "* Installing GRUB and creating user..."

chroot /mnt /bin/bash -c "grub-install --target=x86_64-efi --efi-directory=/boot/efi --bootloader-id=BypassOS"
chroot /mnt /bin/bash -c "grub-mkconfig -o /boot/grub/grub.cfg"
chroot /mnt /bin/bash -c "useradd -m -s /bin/bash user"

clear
echo ""
echo ""
echo "========================================="
echo " Please set a password for user 'user'   "
echo "========================================="
echo ""
echo ""
chroot /mnt passwd user

sync
sleep 2

clear
my_fun
echo ""
echo "* Finishing up..."

umount /mnt/dev
umount /mnt/proc
umount /mnt/sys

umount /mnt/boot/efi
umount /mnt

clear
my_fun
echo ""
echo ""
echo "                                           INSTALLATION COMPLETE!                                 "
echo "                             You can now reboot and remove the installation media.  "
echo ""
