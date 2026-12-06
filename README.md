# bypassOS

**bypassOS** is a lightweight, fast, privacy-first Linux distribution built from the ground up to bypass censorship and protect user data. Designed to run smoothly even on older hardware, it strips away bloatware and tracking while keeping essential security, anti-censorship tools, and smooth desktop visuals ready out of the box.

## Key Features

- **Censorship Circumvention:** Built-in tools and pre-configured network routing to bypass restrictions and Deep Packet Inspection (DPI). Out of the box, bypassOS uses **[BlindDPI](https://github.com/bypassOS-dev/BlindDPI)** — a high-performance traffic obfuscation and DPI bypass tool written in Rust.
- **Zero Telemetry:** Completely free of tracking, analytics, or background data collection.
- **Custom Package Manager:** Written in Rust (currently has a small package repository that is actively growing).
- **Lightweight & Fast:** Minimal footprint (~6 GB disk usage) and ultra-low memory consumption (~500 MB RAM at idle).
- **Pretty Out of the Box:** Powered by **Wayland** with smooth animations and classic **Wobbly Windows** physics enabled by default — proving that a lightweight, security-focused system doesn't have to look boring.

## System Requirements

| Component | Minimum | Recommended |
| :--- | :--- | :--- |
| **Architecture** | x86_64 | x86_64 |
| **RAM** | 512 MB | 1 GB+ |
| **Storage** | 7 GB | 10 GB+ |

## Getting Started

- Download the `.iso` file from the [official website](https://bypassos-dev.github.io/bypassOS_site/) or GitHub Releases.
- Flash it to a USB drive (VirtualBox is not supported yet due to the current kernel configuration).
- Boot your PC and select the USB drive with bypassOS.
- Try it live or install it to your disk:
  ```bash
  sudo ./bypassOS-install.sh
  ```

## Roadmap

- [x] Core system base & minimal footprint optimization (~500 MB RAM)
- [x] Complete removal of telemetry and unnecessary services
- [x] Integration of [BlindDPI](https://github.com/bypassOS-dev/BlindDPI) for network-layer DPI circumvention
- [x] Wayland desktop environment with Wobbly Windows effects
- [x] First public `.iso` release
- [ ] Pre-configured VPN/proxy suite & full-disk encryption options
- [ ] Hardware compatibility & optimization for a wider range of PCs
- [ ] Growing the community

## Contributing

Contributions, bug reports, and security audits are welcome. Feel free to open an issue or submit a pull request. Any help is greatly appreciated!
> Don't forget to leave a star if you liked bypassOS <3
