# Linux build and packaging

English | [日本語](DISTROS.ja.md)

DMM Game Player (Native) is a Linux desktop application built with Tauri, GTK 3, WebKitGTK 4.1, libsoup 3, OpenSSL, Rust, and SvelteKit.

All supported Linux builds and packages target x86_64 only. ARM64/aarch64 is not supported.

> [!IMPORTANT]
> Proton is not bundled. Install Steam Proton, GE-Proton, or `umu-run` separately to play Windows games.

## Package formats

| Format | Build command | Notes |
|---|---|---|
| Arch package | `./packaging/build-packages.sh arch` | Builds from the working tree; targets x86_64. |
| Debian package | `./packaging/build-packages.sh deb` | x86_64 only. Build on Ubuntu 22.04; targets Ubuntu 22.04+ and Debian 12+ with compatible runtime libraries. |
| RPM package | `./packaging/build-packages.sh rpm` | x86_64 only. CI baseline is CentOS Stream 10 with EPEL 10. |
| Unix tarball | `./packaging/build-packages.sh tar` | x86_64 installable `usr/` tree; extract into `/` on a compatible system. |
| Traditional Nix | `nix-build default.nix` | Source build using the caller's `<nixpkgs>`; x86_64-linux only. |
| Nix flake | `nix build .#dmmgp-native` | Source build for x86_64-linux only; ARM64 is not supported. |

Debian and RPM packages are built separately because their native libraries and ABI baselines differ. Dependency metadata can account for alternative package names, but it does not make a binary built on one distribution compatible with every distribution using that package format.

> [!WARNING]
> The RPM CI baseline uses EPEL 10 for WebKitGTK 4.1. RHEL 8/9, CentOS Stream 9, and SLES 15 do not provide the required runtime. Native `.deb`, `.rpm`, and tarball binaries also depend on the build host's glibc and system-library ABI.

The x86_64 Debian package has been checked on Ubuntu 22.04, Ubuntu 24.04, and Debian 13. The CentOS Stream 10 RPM has been checked on CentOS Stream 10, Fedora 45, Rocky Linux 10, and openSUSE Leap 16. These checks do not replace GUI startup, upgrade, and removal testing on each distribution.

The RPM requires the OpenSSL 3 ABI (`libssl.so.3` and `libcrypto.so.3`). Fedora releases using OpenSSL 4 need the OpenSSL 3 compatibility package, such as `openssl3-libs`.

## Build prerequisites

- Node.js 24 or newer (`.nvmrc` selects 24).
- Stable Rust 1.85 or newer and Cargo (the crate uses edition 2024).
- A C compiler, `make`, and `pkg-config`.
- GTK 3, WebKitGTK 4.1, libsoup 3, OpenSSL development files, and librsvg.

Common package names:

| Requirement | Arch | Debian / Ubuntu | Fedora |
|---|---|---|---|
| Compiler and pkg-config | `base-devel`, `pkgconf` | `build-essential`, `pkg-config` | `gcc`, `make`, `pkgconf-pkg-config` |
| GTK 3 | `gtk3` | `libgtk-3-dev` | `gtk3-devel` |
| WebKitGTK 4.1 | `webkit2gtk-4.1` | `libwebkit2gtk-4.1-dev` | `webkit2gtk4.1-devel` |
| libsoup 3 | `libsoup3` | `libsoup-3.0-dev` | `libsoup3-devel` |
| OpenSSL | `openssl` | `libssl-dev` | `openssl-devel` |
| librsvg | `librsvg` | `librsvg2-dev` | `librsvg2-devel` |

Package-format tools are separate from application build dependencies:

| Package format | Additional tools |
|---|---|
| Arch | `makepkg` (`base-devel`) |
| `.deb` | `dpkg-deb`, `fakeroot` |
| `.rpm` | `rpmbuild` |
| Nix | `nix`; traditional builds also need `<nixpkgs>` |

## Build packages

Install npm dependencies and run the relevant preflight:

```sh
npm ci
./packaging/build-packages.sh --check deb
```

The preflight reports missing tools and libraries; it does not install packages. Package-format tools can be supplied with `nix shell`, but application libraries must come from the distribution where the binary is built.

Build package formats individually on their supported build hosts:

```sh
./packaging/build-packages.sh arch
./packaging/build-packages.sh deb
./packaging/build-packages.sh rpm
./packaging/build-packages.sh tar
```

The Arch target creates a local source archive and uses `makepkg`. Debian and RPM targets use Tauri's native bundler. `deb` and `rpm` cannot be combined in one invocation. Package outputs are written to `dist/`.

The tarball contains an installable `usr/` tree rather than project source:

```sh
sudo tar -xzf dmmgp-native-<version>-linux-<arch>.tar.gz -C /
```

> [!CAUTION]
> A tarball has no package-manager uninstall or dependency resolution. Use your distribution's package for routine installations.

## Nix and NixOS

Build or run the flake package:

```sh
nix build .#dmmgp-native
nix run .#dmmgp-native
```

Nix package derivations, including the traditional `default.nix` entry point, support `x86_64-linux` only; ARM64 is not supported. The flake pins nixpkgs through `flake.lock`. Git flakes omit untracked files from the source snapshot, so ensure any local changes needed for the build are tracked by Git.

For development, use the provided Nix shell:

```sh
nix-shell shell.nix
npm ci
npm run tauri dev
```

Enable Nix flakes for `shell.nix`; it supplies the Rust/Node toolchain and native Tauri libraries. `nix develop` is not currently defined by this flake.

To install the flake package from a NixOS configuration, add this repository as a flake input and enable its overlay:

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

The public cache is at <https://dmmgp-native.cachix.org> and currently publishes `x86_64-linux` outputs only. Nix uses a cached build when one is available; otherwise it builds from source.

For NixOS, add the following settings to your configuration:

```nix
{
  nix.settings.extra-substituters = [
    "https://dmmgp-native.cachix.org"
  ];
  nix.settings.extra-trusted-public-keys = [
    "dmmgp-native.cachix.org-1:MdoXkHNB4+iY5ANs0tfvDZMsnnLyK/D3Y9dRF+PzH6M="
  ];
}
```

For other Nix installations, add these lines to `nix.conf`:

```ini
extra-substituters = https://dmmgp-native.cachix.org
extra-trusted-public-keys = dmmgp-native.cachix.org-1:MdoXkHNB4+iY5ANs0tfvDZMsnnLyK/D3Y9dRF+PzH6M=
```

The **Linux packages and Cachix** GitHub Actions workflow is manual. Its cache job is opt-in and requires the repository's Cachix variables and secrets. Cache availability is optional; the package remains buildable from source.

## Runtime dependencies

The launcher uses GTK 3, WebKitGTK 4.1, libsoup 3, OpenSSL, `xdg-utils`, and system runtime libraries. Optional integrations include:

- **Proton (`umu-run`, Steam Proton, or GE-Proton)** to run Windows games; not bundled.
- **xdg-desktop-portal** for native folder selection and desktop notifications. Folder selection has command-line fallbacks (`zenity`/`kdialog`); notifications can fall back to `notify-send`.
- **AppIndicator** (`libayatana-appindicator`) for a tray icon where supported.
- **Noto CJK fonts** for Japanese text rendering.
- **Winetricks** and **curl** for optional prefix tools and WebView2 setup.
- **GameMode** and **vulkan-tools** for optional launch wrappers and GPU diagnostics.

Older enterprise distributions that only package WebKitGTK 4.0, including RHEL 8/9, CentOS Stream 9, and SLES 15, are not supported by these builds.

## Desktop integration

Packages install a desktop entry, AppStream metadata, hicolor icons, and project license notices. The desktop entry registers the `dmmgameplayer://` URI scheme. To set it as the default handler:

```sh
xdg-mime default io.github.tenshou170.dmmgp-native.desktop \
  x-scheme-handler/dmmgameplayer
```
