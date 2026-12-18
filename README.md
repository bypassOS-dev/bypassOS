<div align="center">

# bypassOS

</div>

### bypassOS is a lightweight, fast, privacy-first Linux distribution built from the ground up to bypass censorship and protect user data. Designed to run smoothly even on older hardware, it strips away bloatware and tracking while keeping essential security, anti-censorship tools, and smooth desktop visuals ready out of the box.

<img width="440" alt="20261216_16h23m30s_grim" src="https://github.com/user-attachments/assets/39ec68d1-3f41-4a7e-93a2-6a66fc3e54f0" />
<img width="440" alt="20261216_16h23m49s_grim" src="https://github.com/user-attachments/assets/f81dae4f-40fd-4584-8e30-2bf86ffeb576" />


## Key Features

- **Censorship Circumvention:** Built-in tools and pre-configured network routing to bypass restrictions and Deep Packet Inspection (DPI). Out of the box, bypassOS uses **[BlindDPI](https://github.com/bypassOS-dev/BlindDPI)** — a high-performance traffic obfuscation and DPI bypass tool written in Rust.
- **Zero Telemetry:** Completely free of tracking, analytics, or background data collection.
- **Custom Package Manager:** Written in Rust (currently has a small package repository that is actively growing).
- **Lightweight & Fast:** Minimal footprint (~4,4 GB disk usage) and ultra-low memory consumption (~500 MB RAM at idle).
- **Pretty Out of the Box:** Powered by **Wayland** with smooth animations and classic **Wobbly Windows** physics enabled by default — proving that a lightweight, security-focused system doesn't have to look boring.

## System Requirements

| Component | Minimum | Recommended |
| :--- | :--- | :--- |
| **Architecture** | x86_64(UEFI) | x86_64(UEFI) |
| **RAM** | 1GB | 1 GB+ |
| **Storage** | 7 GB | 10 GB+ |

## Getting Started

- Download the latest **.iso** file from the official website or GitHub Releases.
-  Flash it to a USB drive in UEFI mode (use Rufus in DD Image mode on Windows, or dd on Linux):
```bash
sudo dd if=BypassOS-0.2.iso of=/dev/sdX bs=4M status=progress oflag=sync
```
(VirtualBox tip: enable EFI in System → Motherboard and attach the .iso to the SATA controller in Storage).
- Try it live or install it to your disk:
  ```bash
  sudo ./bypassOS-install.sh
  ```

## Roadmap

- [x] Core system base & minimal footprint optimization (~4.4 GB installed, ~500 MB RAM at idle)
- [x] Complete removal of telemetry and unnecessary services
- [x] Integration of **[BlindDPI](https://github.com/bypassOS-dev/BlindDPI)** for network-layer DPI circumvention
- [x] Wayland desktop environment with Wobbly Windows effects & pixman VM fallback
- [x] Public .iso releases (v0.1 & v0.2.0)
- [ ] Pre-configured Tor / I2P / VPN routing suite & full-disk encryption options
- [ ] Hardware compatibility & optimization for a wider range of PCs and laptops
- [ ] Growing the package repository & community

## Contributing

Contributions, bug reports, and security audits are welcome. Feel free to open an issue or submit a pull request. Any help is greatly appreciated!
> Don't forget to leave a star if you liked bypassOS <3
