# DMM Game Player (Native)

<p align="center">
  <img src="static/favicon.png" alt="DMM Game Player (Native) logo" width="84" />
</p>

<p align="center">
  <strong>English</strong> | <a href="docs/README.ja.md">日本語</a>
</p>

<p align="center">
  <a href="https://github.com/Tenshou170/DMMGamePlayer-Native/releases"><img src="https://img.shields.io/github/v/release/Tenshou170/DMMGamePlayer-Native?include_prereleases&style=flat-square" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Tauri-2.13-24C8D8?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2.13" />
  <img src="https://img.shields.io/badge/Rust-1.85%2B-DEA584?style=flat-square&logo=rust&logoColor=white" alt="Rust 1.85+" />
  <img src="https://img.shields.io/badge/Svelte-5-FF3E00?style=flat-square&logo=svelte&logoColor=white" alt="Svelte 5" />
  <img src="https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black" alt="Linux" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue?style=flat-square" alt="MIT License" /></a>
</p>

A native Linux desktop client for DMM Game Player built with **Tauri**, **Rust**, **SvelteKit**, and **WebKitGTK**.

> [!NOTE]
> This is an **unofficial**, community-developed open-source client and is not affiliated with, endorsed by, or supported by the official service.

## Features

- **Native Linux Desktop Shell**: Lightweight Tauri + WebKitGTK wrapper with system tray integration, `dmmgameplayer://` protocol handling, and per-game desktop shortcuts.
- **Unified Library & Store**: Browse the catalog, manage installed games, and launch titles from a single interface.
- **Built-in Download & Install Pipeline**: Resumable downloads, checksum verification, archive extraction, and install-queue management.
- **Proton-First Windows Compatibility**: Launches Windows titles via Proton (Steam Proton, GE-Proton, or `umu-run`) with shared or per-game prefixes, custom environment variables, and prefix utility tools (`winecfg`, `winetricks`, `regedit`, `taskmgr`, Explorer, command prompt).
- **Browser-Based Authentication & Session Persistence**: Embedded WebView sign-in flow with persisted session state.
- **Built-in CLI & IPC Controller**: Control the running app or launch games from the terminal (`status`, `auth`, `list-games`, `list-browser-games`, `install`, `launch <PRODUCT_ID>`, `uninstall`, `handle-protocol`, `logs`, `notifications`, `show`, `hide`, `navigate`, `quit`).

> [!IMPORTANT]
> **In-app purchases, point charging, and other payment flows are intentionally disabled** in this client. Use an official web browser or client for any billing or purchase actions.

## Screenshots

| Store | My Games |
| :---: | :---: |
| ![Store](docs/screenshots/store.png) | ![My Games](docs/screenshots/mygames.png) |
| **Product Details** | **Download Queue** |
| ![Product Details](docs/screenshots/product-details.png) | ![Download Queue](docs/screenshots/download-queue.png) |

<details>
<summary>More screenshots (Product Description, App Settings, Game Settings, Proton Environment)</summary>

| Product Description | App Settings |
| :---: | :---: |
| ![Product Description](docs/screenshots/product-description.png) | ![App Settings](docs/screenshots/app-settings.png) |
| **Game Settings** | **Proton Environment** |
| ![Game Settings](docs/screenshots/game-settings.png) | ![Proton Environment](docs/screenshots/wine-proton-environment.png) |

</details>

## Installation

### Download Prebuilt Packages

Prebuilt x86_64 Linux packages (`.deb`, `.rpm`, and `.tar.gz` bundles) are published on the [GitHub Releases](https://github.com/Tenshou170/DMMGamePlayer-Native/releases) page. ARM64 is not supported.

See [Distro & Packaging Guide](docs/DISTROS.md) for distribution-specific runtime dependencies and installation notes.

### Build from Source

**Prerequisites:**

- **Rust** `1.85+` (edition `2024`)
- **Node.js** `24+` and `npm`
- **Architecture**: x86_64 Linux only; ARM64 is not supported.
- **Tauri Linux system dependencies**: WebKitGTK 4.1, GTK 3, `libsoup3`, `librsvg`, `openssl`, `pkg-config`, and standard C build tools (see [Distro & Packaging Guide](docs/DISTROS.md) for distro package lists). AppIndicator is optional and only needed for tray-icon support on desktops that use it.

```bash
git clone https://github.com/Tenshou170/DMMGamePlayer-Native.git
cd DMMGamePlayer-Native
npm ci
npm run tauri build -- --no-bundle
```

This builds the application without creating distribution packages. To build a `.deb`, `.rpm`, Arch package, or installable tarball, follow the [Distro & Packaging Guide](docs/DISTROS.md).

For local development with hot-reload:

```bash
npm run tauri dev
```

## Nix / NixOS

The repository ships a `flake.nix` for reproducible package builds and a separate `shell.nix` for development dependencies.

### Binary Cache (Cachix)

A public Cachix cache is configured. When matching store paths have been uploaded, Nix can use them instead of compiling Tauri and Rust dependencies; cache coverage depends on the manually triggered cache workflow. If no matching path is available, Nix builds from source.

- **Substituter:** `https://dmmgp-native.cachix.org`
- **Public Key:** `dmmgp-native.cachix.org-1:MdoXkHNB4+iY5ANs0tfvDZMsnnLyK/D3Y9dRF+PzH6M=`

Using the Cachix CLI:

```bash
cachix use dmmgp-native
```

Or in `/etc/nixos/configuration.nix` (or `~/.config/nix/nix.conf`):

```nix
nix.settings = {
  extra-substituters = [ "https://dmmgp-native.cachix.org" ];
  extra-trusted-public-keys = [
    "dmmgp-native.cachix.org-1:MdoXkHNB4+iY5ANs0tfvDZMsnnLyK/D3Y9dRF+PzH6M="
  ];
};
```

### Build, Run & Develop with Flakes

```bash
# Run directly (x86_64-linux)
nix run github:Tenshou170/DMMGamePlayer-Native

# Build the package locally
nix build

# Enter the development shell via shell.nix (Rust, Node.js, WebKitGTK, pkg-config, etc.)
nix-shell
```

## Documentation

| Topic | English | 日本語 |
| :--- | :--- | :--- |
| Overview | **README** | [README.ja.md](docs/README.ja.md) |
| Distros, Packages & Nix | [DISTROS.md](docs/DISTROS.md) | [DISTROS.ja.md](docs/DISTROS.ja.md) |
| Linux Runtime, Proton & CLI | [LINUX-RUNTIME.md](docs/LINUX-RUNTIME.md) | [LINUX-RUNTIME.ja.md](docs/LINUX-RUNTIME.ja.md) |
| Architecture & IPC | [ARCHITECTURE.md](docs/ARCHITECTURE.md) | [ARCHITECTURE.ja.md](docs/ARCHITECTURE.ja.md) |

## License & Copyright

- Source code in this repository is licensed under the [MIT License](LICENSE).
- Third-party dependency notices are listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) ([日本語](docs/THIRD-PARTY-NOTICES.ja.md)).
- Included trademarks, logos, and brand assets remain the property of their respective owners, including **DMM.com LLC**, **EXNOA LLC**, and **Digital Commerce Co., Ltd.**
