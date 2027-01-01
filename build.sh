#!/bin/bash

# =========== Important ============
echo "======= 0. Important Check ========"

bail() {
   echo "FATAL: $1"
   exit 1
}

if [ "$EUID" -ne 0 ]; then
   bail "Run this script as root to format and mount the partition"
fi

# ================= Check for utils ===================
errors=0
echo "======== 1. Checking for build utilities ========="
# Force switch the language output to English
# And set path for search
LC_ALL=C
PATH=/usr/sbin:/usr/bin:/sbin:/bin

# Checking for utilities that will be used later
grep --version > /dev/null 2> /dev/null || bail "grep does not work"
sed '' /dev/null || bail "sed does not work"
sort   /dev/null || bail "sort does not work"

ver_check() {
   if ! type -p "$2" &>/dev/null; then
     echo "ERROR: Cannot find $2 ($1)"
     errors=1
     return 1
   fi
   v=$("$2" --version 2>&1 | grep -E -o '[0-9]+\.[0-9\.]+[a-z]*' | head -n1)
   if printf '%s\n' "$3" "$v" | sort --version-sort --check &>/dev/null; then
     return 0
   else
     printf "ERROR: %-9s is TOO OLD (%s or later required)\n" "$1" "$3"
     errors=1
     return 1
   fi
}

ver_kernel() {
   kver=$(uname -r | grep -E -o '^[0-9\.]+')
   if printf '%s\n' "$1" "$kver" | sort --version-sort --check &>/dev/null; then
     return 0
   else
     printf "ERROR: Linux Kernel (%s) is TOO OLD (%s or later required)\n" "$kver" "$1"
     errors=1
     return 1
   fi
}

# Coreutils first because --version-sort needs Coreutils >= 7.0
if sort --version |& grep -q uutils; then
    ver_check Coreutils  sort     0.8 || bail "Uutils Coreutils too old, stop"
else
    ver_check Coreutils  sort     8.1 || bail "GNU Coreutils too old, stop"
fi

ver_check Bash           bash     3.2
ver_check Binutils       ld       2.13.1
ver_check Bison          bison    2.7
ver_check Diffutils      diff     2.8.1
ver_check Findutils      find     4.2.31
ver_check Gawk           gawk     4.0.1
ver_check GCC            gcc      5.4
ver_check "GCC (C++)"    g++      5.4
ver_check Grep           grep     2.5.1a
ver_check Gzip           gzip     1.3.12
ver_check M4             m4       1.4.10
ver_check Make           make     4.0
ver_check Patch          patch    2.5.4
ver_check Perl           perl     5.8.8
ver_check Python         python3  3.4
ver_check Sed            sed      4.1.5
ver_check Tar            tar      1.22
ver_check Texinfo        texi2any 5.0
ver_check Xz             xz       5.0.0
ver_kernel 5.10

if ! { mount | grep -q 'devpts on /dev/pts' && [ -e /dev/ptmx ]; }; then
   echo "ERROR: Linux Kernel does NOT support UNIX 98 PTY"
   errors=1
fi

alias_check() {
   if ! "$1" --version 2>&1 | grep -qi "$2"; then
     printf "ERROR: %-4s is NOT %s\n" "$1" "$2"
     errors=1
   fi
}
alias_check awk GNU
alias_check yacc Bison
alias_check sh Bash

if ! printf "int main(){}" | g++ -x c++ -; then
   echo "ERROR: g++ does NOT work"
   errors=1
fi
rm -f a.out

if [ -z "$(nproc 2>/dev/null)" ]; then
   echo "ERROR: nproc is not available or it produces empty output"
   errors=1
fi

if [ "$errors" -eq 0 ]
then
   echo "your system is ready!"
else
   exit 1
fi

echo "======== 2. Choosing and formatting LFS partition ========="
lsblk -o NAME,SIZE,TYPE,FSTYPE,MOUNTPOINT

read -r -p "Enter partition to wipe for LFS (e.g. /dev/sdb2): " lfs_part

if [ ! -b "$lfs_part" ] || [ "$(lsblk -dn -o TYPE "$lfs_part")" != "part" ]; then
   bail "$lfs_part is not a valid partition"
fi

if findmnt -rn -S "$lfs_part" >/dev/null 2>&1; then
   bail "$lfs_part is currently mounted, unmount it first"
fi

if swapon --show=NAME --noheadings | grep -Fxq "$lfs_part"; then
   bail "$lfs_part is used as swap"
fi

echo "WARNING: ALL DATA ON $lfs_part WILL BE ERASED!"
read -r -p "Type $lfs_part again to confirm: " confirm
if [ "$confirm" != "$lfs_part" ]; then
   bail "Aborted by user"
fi

export LFS=/mnt/lfs
umask 022

mkfs -v -t ext4 "$lfs_part" || bail "mkfs failed"
mkdir -pv "$LFS"
mount -v -t ext4 "$lfs_part" "$LFS" || bail "mount failed"
chown root:root "$LFS"
chmod 755 "$LFS"
# Disk is ready here

mirror1="http://mirror.koddos.net/lfs/lfs-packages/lfs-packages-13.1.tar"
mirror2="http://mirror.nju.edu.cn/lfs/lfs-packages/lfs-packages-13.1.tar"
mirror3="https://ftp.ludd.ltu.se/mirrors/lfs/lfs-packages/lfs-packages-13.1.tar"
mirror4="http://ftp.osuosl.org/pub/lfs/lfs-packages/lfs-packages-13.1.tar"

mkdir -pv "$LFS/sources"
chmod -v a+wt "$LFS/sources"

# ============ Download and extract utilities to /sources =============
downloaded=0
for u in "$mirror1" "$mirror2" "$mirror3" "$mirror4"; do
   if wget --continue -O "$LFS/sources/lfs-packages-13.1.tar" "$u"; then
     downloaded=1
     break
   fi
   rm -f "$LFS/sources/lfs-packages-13.1.tar"
done

[ "$downloaded" -eq 1 ] || bail "Failed to download lfs-packages-13.1.tar from all mirrors"

tar -xvf "$LFS/sources/lfs-packages-13.1.tar" -C "$LFS/sources" --strip-components=1 \
   || bail "Failed to extract lfs-packages-13.1.tar"
rm -f "$LFS/sources/lfs-packages-13.1.tar"

# ========= match md5sums ==========
cd "$LFS/sources" || bail "Cannot enter $LFS/sources"
md5sum -c md5sums || bail "Checksum verification failed"

chown root:root "$LFS/sources"/*

# ========= Create a base "skeleton" of root folders ============
mkdir -pv "$LFS"/{etc,var,tools} "$LFS"/usr/{bin,lib,sbin}

for i in bin lib sbin; do
   ln -sfnv "usr/$i" "$LFS/$i"
done

if [ "$(uname -m)" = "x86_64" ]; then
   mkdir -pv "$LFS/lib64"
fi

if ! getent group lfs >/dev/null; then
   groupadd lfs || bail "Failed to add group lfs"
fi

if ! id -u lfs >/dev/null 2>&1; then
   useradd -s /bin/bash -g lfs -m -k /dev/null lfs || bail "Failed to add user lfs"
fi

chown -v lfs "$LFS"/{usr{,/*},var,etc,tools}

if [ "$(uname -m)" = "x86_64" ]; then
   chown -v lfs "$LFS/lib64"
fi

# ========= 4.4 Setting Up the Environment ==========
cat > /home/lfs/.bash_profile << "EOF"
exec env -i HOME=$HOME TERM=$TERM PS1='\u:\w\$ ' /bin/bash
EOF

cat > /home/lfs/.bashrc << "EOF"
set +h
umask 022
LFS=/mnt/lfs
LC_ALL=POSIX
LFS_TGT=$(uname -m)-lfs-linux-gnu
PATH=/usr/bin
if [ ! -L /bin ]; then PATH=/bin:$PATH; fi
PATH=$LFS/tools/bin:$PATH
CONFIG_SITE=$LFS/usr/share/config.site
export LFS LC_ALL LFS_TGT PATH CONFIG_SITE
export MAKEFLAGS=-j$(nproc)
EOF

chown -v lfs:lfs /home/lfs/.bash_profile /home/lfs/.bashrc

[ ! -e /etc/bash.bashrc ] || mv -v /etc/bash.bashrc /etc/bash.bashrc.NOUSE

as_lfs() {
   env -i HOME=/home/lfs TERM="${TERM:-xterm}" \
      su -s /bin/bash lfs -c "source /home/lfs/.bashrc && $1"
}

as_lfs '
   set -e
   cd "$LFS/sources"
   rm -rf binutils-2.47
   tar -xf binutils-2.47.tar.xz
   cd binutils-2.47
   mkdir -v build
   cd build
   ../configure --prefix="$LFS/tools" \
                --with-sysroot="$LFS" \
                --target="$LFS_TGT" \
                --disable-nls \
                --enable-gprofng=no \
                --disable-werror \
                --enable-new-dtags \
                --enable-default-hash-style=gnu
   make
   make install
   cd "$LFS/sources"
   rm -rf binutils-2.47
' || bail "Binutils Pass 1 failed"

as_lfs '
   set -e
   cd "$LFS/sources"
   rm -rf gcc-GCC_VER
   tar -xf gcc-GCC_VER.tar.xz
   cd gcc-GCC_VER
   tar -xf ../mpfr-4.2.2.tar.xz
   mv -v mpfr-4.2.2 mpfr
   tar -xf ../gmp-6.3.0.tar.xz
   mv -v gmp-6.3.0 gmp
   tar -xf ../mpc-1.4.1.tar.xz
   mv -v mpc-1.4.1 mpc
   case $(uname -m) in
     x86_64)
       sed -e "/m64=/s/lib64/lib/" \
           -i.orig gcc/config/i386/t-linux64
     ;;
   esac
   mkdir -v build
   cd       build
   ../configure                  \
    --target=$LFS_TGT         \
    --prefix=$LFS/tools       \
    --with-glibc-version=2.44 \
    --with-sysroot=$LFS       \
    --with-newlib             \
    --without-headers         \
    --enable-default-pie      \
    --enable-default-ssp      \
    --disable-fixincludes     \
    --disable-nls             \
    --disable-shared          \
    --disable-multilib        \
    --disable-threads         \
    --disable-libatomic       \
    --disable-libgomp         \
    --disable-libquadmath     \
    --disable-libssp          \
    --disable-libvtv          \
    --disable-libstdcxx       \
    --enable-languages=c,c++
   make
   make install
   cat ../gcc/{limitx,glimits,limity}.h > \
      "$($LFS_TGT-gcc -print-file-name=include)/limits.h"
   cd "$LFS/sources"
   rm -rf gcc-GCC_VER
' || bail "GCC Pass 1 failed"

as_lfs '
   set -e
   cd "$LFS/sources"
   rm -rf linux-7.1.8
   tar -xf linux-7.1.8.tar.xz
   cd linux-7.1.8
   make mrproper
   make headers
   find usr/include -type f ! -name "*.h" -delete
   cp -rv usr/include "$LFS/usr"
   cd "$LFS/sources"
   rm -rf linux-7.1.8
' || bail "Linux API Headers failed"

as_lfs '
   set -e
   cd "$LFS/sources"
   rm -rf glibc-2.44
   tar -xf glibc-2.44.tar.xz
   cd glibc-2.44

   case $(uname -m) in
     i?86)   ln -sfv ld-linux.so.2 "$LFS/lib/ld-lsb.so.3" ;;
     x86_64) ln -sfv ../lib/ld-linux-x86-64.so.2 "$LFS/lib64"
             ln -sfv ../lib/ld-linux-x86-64.so.2 "$LFS/lib64/ld-lsb-x86-64.so.3" ;;
   esac

   patch -Np1 -i ../glibc-fhs-1.patch
   patch -Np1 -i ../glibc-2.44-upstream_fixes-1.patch

   mkdir -v build
   cd build
   echo "rootsbindir=/usr/sbin" > configparms

   ../configure \
      --prefix=/usr \
      --host="$LFS_TGT" \
      --build="$(../scripts/config.guess)" \
      --disable-nscd \
      libc_cv_slibdir=/usr/lib \
      --enable-kernel=5.10

   make || make -j1
   make DESTDIR="$LFS" install
   sed "/RTLDLIST=/s@/usr@@g" -i "$LFS/usr/bin/ldd"

   echo "int main(){}" | "$LFS_TGT-gcc" -x c - -v -Wl,--verbose &> dummy.log
   "$LFS_TGT-readelf" -l a.out | grep -q ": /lib.*/ld-linux"
   rm -v a.out dummy.log

   cd "$LFS/sources"
   rm -rf glibc-2.44
' || bail "Glibc failed"

as_lfs '
   set -e
   cd "$LFS/sources"
   rm -rf gcc-16.2.0
   tar -xf gcc-16.2.0.tar.xz
   cd gcc-16.2.0
   mkdir -v build
   cd build

   ../libstdc++-v3/configure \
      --host="$LFS_TGT" \
      --build="$(../config.guess)" \
      CXX="$LFS_TGT-gcc" \
      --prefix=/usr \
      --disable-multilib \
      --disable-nls \
      --disable-libstdcxx-pch \
      --with-gxx-include-dir="/tools/$LFS_TGT/include/c++/16.2.0"

   make
   make DESTDIR="$LFS" install
   rm -v "$LFS"/usr/lib/lib{stdc++{,exp,fs},supc++}.la

   cd "$LFS/sources"
   rm -rf gcc-16.2.0
' || bail "Libstdc++ failed"

as_lfs '
   set -e
   mkdir -pv "$LFS/usr/share"
   cat > "$LFS/usr/share/config.site" << "EOF"
ac_cv_func_posix_spawn_file_actions_addchdir=yes
ac_cv_func_posix_spawn_file_actions_addfchdir=yes
EOF

   cd "$LFS/sources"
   rm -rf m4-1.4.21
   tar -xf m4-1.4.21.tar.xz
   cd m4-1.4.21

   ./configure --prefix=/usr \
               --host="$LFS_TGT" \
               --build="$(build-aux/config.guess)"

   make
   make DESTDIR="$LFS" install

   cd "$LFS/sources"
   rm -rf m4-1.4.21
' || bail "M4 failed"

as_lfs '
   set -e
   cd "$LFS/sources"
   rm -rf ncurses-6.6
   tar -xf ncurses-6.6.tar.gz
   cd ncurses-6.6

   mkdir build
   cd build
   ../configure --prefix="$LFS/tools" AWK=gawk
   make -C include
   make -C progs tic
   install progs/tic "$LFS/tools/bin"
   cd ..

   ./configure --prefix=/usr \
               --host="$LFS_TGT" \
               --build="$(./config.guess)" \
               --mandir=/usr/share/man \
               --with-manpage-format=normal \
               --with-shared \
               --without-normal \
               --with-cxx-shared \
               --without-debug \
               --without-ada \
               --disable-stripping \
               AWK=gawk

   make
   make DESTDIR="$LFS" install
   ln -sfnv libncursesw.so "$LFS/usr/lib/libncurses.so"
   sed -e "s/^#if.*XOPEN.*$/#if 1/" \
       -i "$LFS/usr/include/curses.h"

   cd "$LFS/sources"
   rm -rf ncurses-6.6
' || bail "Ncurses failed"