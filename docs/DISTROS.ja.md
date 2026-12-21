# Linux ビルド・パッケージングガイド

[English](DISTROS.md) | 日本語

DMM Game Player (Native) は Tauri、GTK 3、WebKitGTK 4.1、libsoup 3、OpenSSL、Rust、SvelteKit で構築された Linux デスクトップアプリケーションです。

サポート対象の Linux ビルドおよびパッケージはすべて x86_64 のみです。ARM64 / aarch64 はサポートしていません。

> [!IMPORTANT]
> Proton は同梱されません。Windows ゲームを起動するには、Steam Proton、GE-Proton、または `umu-run` を別途インストールしてください。

## パッケージ形式

| 形式 | ビルドコマンド | 備考 |
|---|---|---|
| Arch パッケージ | `./packaging/build-packages.sh arch` | 作業ツリーからビルド。x86_64 向け。 |
| Debian パッケージ | `./packaging/build-packages.sh deb` | x86_64 のみ。Ubuntu 22.04 でビルド。互換ライブラリを備えた Ubuntu 22.04+ / Debian 12+ 向け。 |
| RPM パッケージ | `./packaging/build-packages.sh rpm` | x86_64 のみ。CI ベースラインは CentOS Stream 10 + EPEL 10。 |
| Unix tarball | `./packaging/build-packages.sh tar` | x86_64 向けのインストール可能な `usr/` ツリーを圧縮。互換システムの `/` に展開。 |
| 従来型 Nix | `nix-build default.nix` | 呼び出し側の `<nixpkgs>` を使ったソースビルド。x86_64-linux のみ。 |
| Nix flake | `nix build .#dmmgp-native` | x86_64-linux のみ。ARM64 は未サポート。 |

Debian パッケージと RPM はネイティブライブラリおよび ABI ベースラインが異なるため、別々にビルドします。依存メタデータにパッケージ名の代替候補を記述しても、同じ形式を採用するすべてのディストリビューションとの互換性が保証されるわけではありません。

> [!WARNING]
> RPM の CI ベースラインは WebKitGTK 4.1 のため EPEL 10 を使用します。RHEL 8/9、CentOS Stream 9、SLES 15 には必要なランタイムがありません。ネイティブ `.deb` / `.rpm` / tarball はビルド環境の glibc とシステムライブラリ ABI にも依存します。

x86_64 Debian パッケージは Ubuntu 22.04、Ubuntu 24.04、Debian 13 で確認済みです。CentOS Stream 10 の RPM は CentOS Stream 10、Fedora 45、Rocky Linux 10、openSUSE Leap 16 で確認済みです。各ディストリビューションでの GUI 起動、アップグレード、削除試験を代替するものではありません。

RPM は OpenSSL 3 ABI（`libssl.so.3` / `libcrypto.so.3`）を必要とします。OpenSSL 4 を採用する Fedora では `openssl3-libs` などの OpenSSL 3 互換パッケージが必要です。

## ビルド要件

- Node.js 24 以上（`.nvmrc` で 24 を指定）
- 安定版 Rust 1.85 以上および Cargo（crate は edition 2024）
- C コンパイラ、`make`、`pkg-config`
- GTK 3、WebKitGTK 4.1、libsoup 3、OpenSSL 開発用ファイル、librsvg

主なディストリビューションでのパッケージ名：

| 要件 | Arch | Debian / Ubuntu | Fedora |
|---|---|---|---|
| コンパイラ・pkg-config | `base-devel`, `pkgconf` | `build-essential`, `pkg-config` | `gcc`, `make`, `pkgconf-pkg-config` |
| GTK 3 | `gtk3` | `libgtk-3-dev` | `gtk3-devel` |
| WebKitGTK 4.1 | `webkit2gtk-4.1` | `libwebkit2gtk-4.1-dev` | `webkit2gtk4.1-devel` |
| libsoup 3 | `libsoup3` | `libsoup-3.0-dev` | `libsoup3-devel` |
| OpenSSL | `openssl` | `libssl-dev` | `openssl-devel` |
| librsvg | `librsvg` | `librsvg2-dev` | `librsvg2-devel` |

パッケージ形式ごとの追加ツール：

| 形式 | 追加ツール |
|---|---|
| Arch | `makepkg`（`base-devel`） |
| `.deb` | `dpkg-deb`, `fakeroot` |
| `.rpm` | `rpmbuild` |
| Nix | `nix`。従来型ビルドでは `<nixpkgs>` も必要 |

## パッケージのビルド

npm 依存関係をインストールして、対象形式の事前チェックを実行します。

```sh
npm ci
./packaging/build-packages.sh --check deb
```

事前チェックは不足しているツールやライブラリを表示しますが、パッケージを自動インストールしません。パッケージ形式用ツールは `nix shell` から利用できますが、アプリのビルドライブラリはビルド対象ディストリビューションから用意してください。

各形式は対応するビルドホストで個別に作成します。

```sh
./packaging/build-packages.sh arch
./packaging/build-packages.sh deb
./packaging/build-packages.sh rpm
./packaging/build-packages.sh tar
```

Arch ターゲットはローカルソースアーカイブを作成して `makepkg` を使用します。Debian / RPM は Tauri のネイティブバンドラーを使用します。`deb` と `rpm` は同じ呼び出しでビルドできません。成果物は `dist/` に出力されます。

tarball はソースコードではなく、インストール可能な `usr/` ツリーを含みます。

```sh
sudo tar -xzf dmmgp-native-<version>-linux-<arch>.tar.gz -C /
```

> [!CAUTION]
> tarball にはパッケージマネージャーによるアンインストールや依存解決機能がありません。通常の利用にはディストリビューション向けパッケージをお勧めします。

## Nix / NixOS

Flake パッケージをビルドまたは実行します。

```sh
nix build .#dmmgp-native
nix run .#dmmgp-native
```

従来型の `default.nix` を含む Nix パッケージは `x86_64-linux` のみをサポートし、ARM64 は未サポートです。Flake は `flake.lock` の nixpkgs を使用します。Git flake は未追跡ファイルをソースに含めないため、ビルドに必要なローカル変更は Git に追加してください。

開発時は Nix シェルを使用します。

```sh
nix-shell shell.nix
npm ci
npm run tauri dev
```

`shell.nix` は Rust / Node.js ツールチェーンと Tauri 用ネイティブライブラリを提供します。現在、この flake は `nix develop` 用の `devShell` を定義していません。

NixOS 設定の Flake input として追加し、提供される overlay を有効にしてパッケージを導入できます。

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

公開キャッシュは <https://dmmgp-native.cachix.org> で、現在 `x86_64-linux` 向けのみを公開しています。キャッシュ済みビルドがない場合はソースからビルドします。

NixOS の設定例：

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

その他の Nix 環境では `nix.conf` に以下を追加します。

```ini
extra-substituters = https://dmmgp-native.cachix.org
extra-trusted-public-keys = dmmgp-native.cachix.org-1:MdoXkHNB4+iY5ANs0tfvDZMsnnLyK/D3Y9dRF+PzH6M=
```

**Linux packages and Cachix** GitHub Actions ワークフローは手動実行です。キャッシュジョブはオプトインで、リポジトリの Cachix 変数とシークレットが必要です。キャッシュが利用できなくてもソースからビルドできます。

## 実行時依存関係

ランチャーは GTK 3、WebKitGTK 4.1、libsoup 3、OpenSSL、`xdg-utils`、システムランタイムを使用します。任意の連携機能：

- **Proton（`umu-run`、Steam Proton、または GE-Proton）**: Windows ゲームの実行（非同梱）。
- **xdg-desktop-portal**: ネイティブフォルダー選択とデスクトップ通知。フォルダー選択は `zenity` / `kdialog`、通知は `notify-send` にフォールバックする場合があります。
- **AppIndicator**（`libayatana-appindicator`）: 対応環境でのトレイアイコン。
- **Noto CJK フォント**: 日本語テキスト表示の改善。
- **Winetricks / curl**: 任意のプレフィックスツールと WebView2 セットアップ。
- **GameMode / vulkan-tools**: 任意の起動ラッパーと GPU 診断。

RHEL 8/9、CentOS Stream 9、SLES 15 など WebKitGTK 4.0 のみを提供する古いエンタープライズディストリビューションは、これらのビルドではサポート対象外です。

## デスクトップ統合

各パッケージはデスクトップエントリ、AppStream メタデータ、hicolor アイコン、ライセンス通知をインストールし、`dmmgameplayer://` URI スキームを登録します。既定の URI ハンドラーを設定するには：

```sh
xdg-mime default io.github.tenshou170.dmmgp-native.desktop \
  x-scheme-handler/dmmgameplayer
```
