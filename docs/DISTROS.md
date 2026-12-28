# Linux build and packaging

English | [日本語](DISTROS.ja.md)

DMM Game Player (Native) is an x86_64 Linux desktop application built with Tauri, GTK 3, WebKitGTK 4.1, libsoup 3, OpenSSL, Rust, and SvelteKit. ARM64/aarch64 is not supported.

> [!IMPORTANT]
> Proton is not bundled. Install Steam Proton, GE-Proton, `umu-run`, or download a Proton release into `~/.local/share/dmmgp-native/runners/` to play Windows games.

## Package formats

| Format | Build command | Notes |
|---|---|---|
| Arch package | `./packaging/build-packages.sh arch` | x86_64 `.pkg.tar.zst` built from the working tree. |
| Debian package | `./packaging/build-packages.sh deb` | x86_64 only. Built on Ubuntu 22.04 for Ubuntu 22.04+ / Debian 12+. |
| RPM package | `./packaging/build-packages.sh rpm` | x86_64 only. CI baseline is CentOS Stream 10 with EPEL 10. |
| Unix tarball | `./packaging/build-packages.sh tar` | x86_64 installable `usr/` tree; extract into `/` on a compatible system. |
| Traditional Nix | `nix-build default.nix` | Source build using `<nixpkgs>`; x86_64-linux only. |
| Nix flake | `nix build .#dmmgp-native` | Source build for x86_64-linux only. |

> [!WARNING]
> The RPM CI baseline uses EPEL 10 for WebKitGTK 4.1 and requires OpenSSL 3 ABI (`libssl.so.3` / `libcrypto.so.3`). RHEL 8/9, CentOS Stream 9, and SLES 15 are not supported.

## Build prerequisites

- Node.js 24+ (`.nvmrc` selects 24) and `npm`.
- Stable Rust 1.85+ and Cargo (edition 2024).
- C compiler, `make`, `pkg-config`, GTK 3, WebKitGTK 4.1, libsoup 3, OpenSSL dev files, and librsvg.

| Requirement | Arch | Debian / Ubuntu | Fedora / CentOS Stream 10 |
|---|---|---|---|
| Compiler / pkg-config | `base-devel`, `pkgconf` | `build-essential`, `pkg-config` | `gcc`, `make`, `pkgconf-pkg-config` |
| GTK 3 | `gtk3` | `libgtk-3-dev` | `gtk3-devel` |
| WebKitGTK 4.1 | `webkit2gtk-4.1` | `libwebkit2gtk-4.1-dev` | `webkit2gtk4.1-devel` |
| libsoup 3 | `libsoup3` | `libsoup-3.0-dev` | `libsoup3-devel` |
| OpenSSL | `openssl` | `libssl-dev` | `openssl-devel` |
| librsvg | `librsvg` | `librsvg2-dev` | `librsvg2-devel` |
| AppIndicator (bundling / tray) | `libayatana-appindicator` | `libayatana-appindicator3-dev` | `libayatana-appindicator-gtk3-devel` |

## Build packages

```sh
npm ci
./packaging/build-packages.sh --check deb
./packaging/build-packages.sh arch
./packaging/build-packages.sh deb
./packaging/build-packages.sh rpm
./packaging/build-packages.sh tar
```

Outputs are written to `dist/`. `deb` and `rpm` must be built in separate invocations on their respective baselines.

For tarballs:

```sh
sudo tar -xzf dmmgp-native-<version>-linux-x86_64.tar.gz -C /
```

## Nix and NixOS

Build, run, or enter the dev shell with flakes (`x86_64-linux` only):

```sh
nix build .#dmmgp-native
nix run .#dmmgp-native
nix develop
```

Traditional Nix entry points (`default.nix` and `shell.nix`) are also available:

```sh
nix-build default.nix
nix-shell shell.nix
```

To install via the flake overlay in NixOS:

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    dmmgp-native.url = "github:Tenshou170/DMMGamePlayer-Native";
  };

  outputs = { self, nixpkgs, dmmgp-native, ... }: {
    nixosConfigurations.example = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ({ pkgs, ... }: {
          nixpkgs.overlays = [ dmmgp-native.overlays.default ];
          environment.systemPackages = [ pkgs.dmmgp-native ];
        })
      ];
    };
  };
}
```

### Cachix binary cache

Public `x86_64-linux` binary cache: <https://dmmgp-native.cachix.org>

```nix
{
  nix.settings.extra-substituters = [ "https://dmmgp-native.cachix.org" ];
  nix.settings.extra-trusted-public-keys = [
    "dmmgp-native.cachix.org-1:MdoXkHNB4+iY5ANs0tfvDZMsnnLyK/D3Y9dRF+PzH6M="
  ];
}
```

Or in `nix.conf`:

```ini
extra-substituters = https://dmmgp-native.cachix.org
extra-trusted-public-keys = dmmgp-native.cachix.org-1:MdoXkHNB4+iY5ANs0tfvDZMsnnLyK/D3Y9dRF+PzH6M=
```

The **Package Release and Cachix** GitHub Actions workflow (`build.yml`) builds all x86_64 package targets (`.deb`, `.rpm`, Arch `.pkg.tar.zst`, `.tar.gz`), populates Cachix, and creates/updates the GitHub Release on `main`.

## Runtime dependencies & desktop integration

Required: GTK 3, WebKitGTK 4.1, libsoup 3, OpenSSL, `xdg-utils`.

Optional:
- **Proton / `umu-run`** for Windows games (not bundled).
- **xdg-desktop-portal** for native folder picker and notifications (`zenity`/`kdialog` and `notify-send` fallbacks exist).
- **AppIndicator** (`libayatana-appindicator`) for system tray icon support.
- **Noto CJK fonts** for Japanese/Chinese text rendering.
- **Winetricks**, **curl**, **GameMode**, **MangoHud**, **Gamescope**, and **vulkan-tools** for prefix tools, overlays, and diagnostics.

Register the `dmmgameplayer://` URI handler manually if needed:

```sh
xdg-mime default io.github.tenshou170.dmmgp-native.desktop \
  x-scheme-handler/dmmgameplayer
```
