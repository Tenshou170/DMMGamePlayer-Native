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
  <img src="https://img.shields.io/badge/Platform-x86__64%20Linux-FCC624?style=flat-square&logo=linux&logoColor=black" alt="x86_64 Linux" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue?style=flat-square" alt="MIT License" /></a>
</p>

An unofficial native x86_64 Linux desktop client for DMM Game Player built with **Tauri**, **Rust**, **SvelteKit**, and **WebKitGTK**.

> [!NOTE]
> This is an **unofficial**, community-developed open-source client and is not affiliated with, endorsed by, or supported by the official service.

## Features

- **Native Linux Desktop Shell**: Tauri + WebKitGTK app with English, Japanese, and Simplified Chinese locales, system tray integration (with recently played quick-launch items), `dmmgameplayer://` URI handling, WebKit crash recovery, structured session logs, and optional Discord Rich Presence.
- **Unified Store & Library**: Browse stores, catalogs, rankings, subscriptions, missions, coupons, and notifications; launch browser games in dedicated WebKit windows with shared session persistence and local playtime tracking.
- **Resumable Download Pipeline**: Progress tracking, pause/resume, cancellation, speed limiting, checksum verification, and restart-safe install queue.
- **Proton-First Windows Compatibility**: Launches Windows titles via `umu-run` or Proton directly, with shared or per-game prefixes, reserved env-var guards, GameMode/MangoHud/Gamescope/Wayland/HDR/FPS-limit controls, and NixOS-aware Vulkan/GPU discovery.
- **Managed Local Proton Catalog**: Lists and installs x86_64 releases from GE-Proton, DWProton, Proton-CachyOS (`stable`/`preview`), and Proton-Wineland into `~/.local/share/dmmgp-native/runners/` without modifying Steam's `compatibilitytools.d`.
- **Prefix & Shortcut Utilities**: `winetricks`, WebView2 setup, running arbitrary `.exe`/`.bat`/`.cmd`/`.msi`/`.reg` files inside a game prefix, savedata backup rotation (keeps 10) and restore, `.desktop` shortcuts, and Steam `shortcuts.vdf` export.
- **Built-in CLI & IPC Controller**: Control the running app or manage games from the terminal (`status`, `auth`, `list-games`, `list-browser-games`, `install`, `launch <PRODUCT_ID>`, `stop <PRODUCT_ID>`, `uninstall`, `handle-protocol`, `logs`, `notifications`, `show`, `hide`, `navigate`, `quit`).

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

Prebuilt **x86_64 Linux** packages (`.deb`, `.rpm`, Arch `.pkg.tar.zst`, and `.tar.gz` bundles) are published on the [GitHub Releases](https://github.com/Tenshou170/DMMGamePlayer-Native/releases) page. ARM64 is not supported.

See [Distro & Packaging Guide](docs/DISTROS.md) for distribution-specific runtime dependencies and installation notes.

### Build from Source

**Prerequisites:**

- **Rust** `1.85+` (edition `2024`)
- **Node.js** `24+` and `npm`
- **Architecture**: x86_64 Linux only
- **System libraries**: WebKitGTK 4.1, GTK 3, `libsoup3`, `librsvg`, `openssl`, `pkg-config`, standard C build tools, and optionally `libayatana-appindicator3` for tray icons (see [Distro & Packaging Guide](docs/DISTROS.md)).

```bash
git clone https://github.com/Tenshou170/DMMGamePlayer-Native.git
cd DMMGamePlayer-Native
npm ci
npm run tauri build -- --no-bundle
```

For local development with hot-reload:

```bash
npm run tauri dev
```

## Nix / NixOS

The repository ships a `flake.nix` (with `packages`, `apps`, `overlays.default`, and `devShells.x86_64-linux.default`) plus `default.nix` and `shell.nix`.

### Binary Cache (Cachix)

Prebuilt `x86_64-linux` store paths are cached on Cachix when populated by the release workflow:

- **Substituter:** `https://dmmgp-native.cachix.org`
- **Public Key:** `dmmgp-native.cachix.org-1:MdoXkHNB4+iY5ANs0tfvDZMsnnLyK/D3Y9dRF+PzH6M=`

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

# Enter the development shell (supports both `nix develop` and `nix-shell`)
nix develop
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
