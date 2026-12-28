# Linux ビルドとパッケージング

[English](DISTROS.md) | 日本語

DMM Game Player (Native) は Tauri・GTK 3・WebKitGTK 4.1・libsoup 3・OpenSSL・Rust・SvelteKit で構築された x86_64 Linux デスクトップアプリケーションです。ARM64 / aarch64 は未サポートです。

> [!IMPORTANT]
> Proton は同梱されません。Windows ゲームを起動するには、Steam Proton、GE-Proton、`umu-run`、または `~/.local/share/dmmgp-native/runners/` へ導入した Proton を使用してください。

## パッケージ形式

| 形式 | ビルドコマンド | 備考 |
|---|---|---|
| Arch パッケージ | `./packaging/build-packages.sh arch` | 作業ツリーから x86_64 `.pkg.tar.zst` をビルド。 |
| Debian パッケージ | `./packaging/build-packages.sh deb` | x86_64 のみ。Ubuntu 22.04 でビルド（Ubuntu 22.04+ / Debian 12+ 向け）。 |
| RPM パッケージ | `./packaging/build-packages.sh rpm` | x86_64 のみ。CI ベースラインは CentOS Stream 10 + EPEL 10。 |
| Unix tarball | `./packaging/build-packages.sh tar` | x86_64 向け `usr/` ツリー。互換環境で `/` に展開。 |
| 従来型 Nix | `nix-build default.nix` | `<nixpkgs>` を使用したソースビルド（x86_64-linux のみ）。 |
| Nix flake | `nix build .#dmmgp-native` | x86_64-linux のみのソースビルド。 |

> [!WARNING]
> RPM の CI ベースラインは WebKitGTK 4.1 のために EPEL 10 を使用し、OpenSSL 3 ABI（`libssl.so.3` / `libcrypto.so.3`）を要求します。RHEL 8/9、CentOS Stream 9、SLES 15 は未サポートです。

## ビルド前提条件

- Node.js 24+（`.nvmrc` で 24 を指定）および `npm`。
- Stable Rust 1.85+ および Cargo（edition 2024）。
- C コンパイラ、`make`、`pkg-config`、GTK 3、WebKitGTK 4.1、libsoup 3、OpenSSL 開発ファイル、librsvg。

| 要件 | Arch | Debian / Ubuntu | Fedora / CentOS Stream 10 |
|---|---|---|---|
| コンパイラ / pkg-config | `base-devel`, `pkgconf` | `build-essential`, `pkg-config` | `gcc`, `make`, `pkgconf-pkg-config` |
| GTK 3 | `gtk3` | `libgtk-3-dev` | `gtk3-devel` |
| WebKitGTK 4.1 | `webkit2gtk-4.1` | `libwebkit2gtk-4.1-dev` | `webkit2gtk4.1-devel` |
| libsoup 3 | `libsoup3` | `libsoup-3.0-dev` | `libsoup3-devel` |
| OpenSSL | `openssl` | `libssl-dev` | `openssl-devel` |
| librsvg | `librsvg` | `librsvg2-dev` | `librsvg2-devel` |
| AppIndicator（バンドル / トレイ） | `libayatana-appindicator` | `libayatana-appindicator3-dev` | `libayatana-appindicator-gtk3-devel` |

## パッケージのビルド

```sh
npm ci
./packaging/build-packages.sh --check deb
./packaging/build-packages.sh arch
./packaging/build-packages.sh deb
./packaging/build-packages.sh rpm
./packaging/build-packages.sh tar
```

出力先は `dist/` です。`deb` と `rpm` はそれぞれのベースライン環境で個別にビルドしてください。

tarball の展開例:

```sh
sudo tar -xzf dmmgp-native-<version>-linux-x86_64.tar.gz -C /
```

## Nix / NixOS

Flake でビルド・実行・開発シェルを利用できます（`x86_64-linux` のみ）:

```sh
nix build .#dmmgp-native
nix run .#dmmgp-native
nix develop
```

従来型の `default.nix` と `shell.nix` も利用可能です:

```sh
nix-build default.nix
nix-shell shell.nix
```

NixOS の Flake overlay で導入する例:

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

### Cachix バイナリキャッシュ

公開 `x86_64-linux` キャッシュ: <https://dmmgp-native.cachix.org>

```nix
{
  nix.settings.extra-substituters = [ "https://dmmgp-native.cachix.org" ];
  nix.settings.extra-trusted-public-keys = [
    "dmmgp-native.cachix.org-1:MdoXkHNB4+iY5ANs0tfvDZMsnnLyK/D3Y9dRF+PzH6M="
  ];
}
```

`nix.conf` の場合:

```ini
extra-substituters = https://dmmgp-native.cachix.org
extra-trusted-public-keys = dmmgp-native.cachix.org-1:MdoXkHNB4+iY5ANs0tfvDZMsnnLyK/D3Y9dRF+PzH6M=
```

GitHub Actions の **Package Release and Cachix** ワークフロー（`build.yml`）は、すべての x86_64 パッケージ（`.deb`、`.rpm`、Arch `.pkg.tar.zst`、`.tar.gz`）のビルド、Cachix へのアップロード、`main` ブランチでの GitHub Release 作成・更新を一括で実行します。

## 実行時依存関係とデスクトップ統合

必須: GTK 3、WebKitGTK 4.1、libsoup 3、OpenSSL、`xdg-utils`。

任意:
- **Proton / `umu-run`**: Windows ゲーム実行用（非同梱）。
- **xdg-desktop-portal**: ネイティブフォルダ選択と通知（`zenity` / `kdialog`、`notify-send` フォールバックあり）。
- **AppIndicator**（`libayatana-appindicator`）: システムトレイアイコン表示。
- **Noto CJK フォント**: 日本語・中国語表示。
- **Winetricks**、`curl`、**GameMode**、**MangoHud**、**Gamescope**、`vulkan-tools`: プレフィックスツール、オーバーレイ、診断。

`dmmgameplayer://` URI ハンドラを手動登録する場合:

```sh
xdg-mime default io.github.tenshou170.dmmgp-native.desktop \
  x-scheme-handler/dmmgameplayer
```
