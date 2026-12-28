# DMM Game Player (Native)

<p align="center">
  <img src="../static/favicon.png" alt="DMM Game Player (Native) ロゴ" width="84" />
</p>

<p align="center">
  <a href="../README.md">English</a> | <strong>日本語</strong>
</p>

<p align="center">
  <a href="https://github.com/Tenshou170/DMMGamePlayer-Native/releases"><img src="https://img.shields.io/github/v/release/Tenshou170/DMMGamePlayer-Native?include_prereleases&style=flat-square" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Tauri-2.13-24C8D8?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2.13" />
  <img src="https://img.shields.io/badge/Rust-1.85%2B-DEA584?style=flat-square&logo=rust&logoColor=white" alt="Rust 1.85+" />
  <img src="https://img.shields.io/badge/Svelte-5-FF3E00?style=flat-square&logo=svelte&logoColor=white" alt="Svelte 5" />
  <img src="https://img.shields.io/badge/Platform-x86__64%20Linux-FCC624?style=flat-square&logo=linux&logoColor=black" alt="x86_64 Linux" />
  <a href="../LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue?style=flat-square" alt="MIT License" /></a>
</p>

**Tauri**、**Rust**、**SvelteKit**、**WebKitGTK** で構築された、x86_64 Linux 向けの非公式ネイティブ DMM Game Player デスクトップクライアントです。

> [!NOTE]
> 本プロジェクトはコミュニティによって開発された**非公式**のオープンソースクライアントであり、公式サービスとの提携・承認・サポート関係はありません。

## 主な機能

- **ネイティブ Linux デスクトップシェル**: Tauri + WebKitGTK によるデスクトップアプリ。英語・日本語・簡体字中国語の多言語 UI、システムトレイ（最近プレイしたゲームのクイック起動対応）、`dmmgameplayer://` URI 処理、WebKit クラッシュ自動復旧、構造化ログ、Discord Rich Presence（任意）を搭載。
- **統合ストア＆ライブラリ**: ストア、カタログ、ランキング、遊び放題、ミッション、クーポン、通知を一つの画面で利用可能。ブラウザゲームは共有セッション付きの専用 WebKit ウィンドウで起動し、プレイ時間をローカル記録。
- **レジューム対応ダウンロードパイプライン**: 進捗表示、一時停止・再開、キャンセル、速度制限、チェックサム検証、再起動をまたぐキュー保持に対応。
- **Proton 中心の Windows 互換実行**: `umu-run` または Proton 直接起動に対応。共通／ゲーム別プレフィックス、予約環境変数保護、GameMode / MangoHud / Gamescope / Wayland / HDR / フレームレート上限設定、NixOS 対応の Vulkan / GPU 検出を備えています。
- **ローカル Proton カタログ管理**: Steam の `compatibilitytools.d` を変更せず、GE-Proton、DWProton、Proton-CachyOS（`stable` / `preview`）、Proton-Wineland の x86_64 リリースを `~/.local/share/dmmgp-native/runners/` に取得・管理。
- **プレフィックス＆ショートカット支援**: `winetricks`、WebView2 導入、プレフィックス内での `.exe` / `.bat` / `.cmd` / `.msi` / `.reg` 実行、セーブデータのローテーション付きバックアップ（最新 10 件保持）・復元、`.desktop` ショートカット作成、Steam `shortcuts.vdf` エクスポートに対応。
- **内蔵 CLI＆IPC コントローラ**: ターミナルから起動中のアプリ操作やゲーム管理が可能（`status`、`auth`、`list-games`、`list-browser-games`、`install`、`launch <PRODUCT_ID>`、`stop <PRODUCT_ID>`、`uninstall`、`handle-protocol`、`logs`、`notifications`、`show`、`hide`、`navigate`、`quit`）。

> [!IMPORTANT]
> 本クライアントでは**アプリ内課金、ポイントチャージ、その他の決済機能は意図的に無効化**されています。課金や購入手続きには公式の Web ブラウザまたは公式クライアントをご利用ください。

## スクリーンショット

| ストア | マイゲーム |
| :---: | :---: |
| ![ストア](screenshots/store.png) | ![マイゲーム](screenshots/mygames.png) |
| **作品詳細** | **ダウンロードキュー** |
| ![作品詳細](screenshots/product-details.png) | ![ダウンロードキュー](screenshots/download-queue.png) |

<details>
<summary>その他のスクリーンショット（作品説明、アプリ設定、ゲーム設定、Proton 環境）</summary>

| 作品説明 | アプリ設定 |
| :---: | :---: |
| ![作品説明](screenshots/product-description.png) | ![アプリ設定](screenshots/app-settings.png) |
| **ゲーム設定** | **Proton 環境** |
| ![ゲーム設定](screenshots/game-settings.png) | ![Proton 環境](screenshots/wine-proton-environment.png) |

</details>

## インストール

### ビルド済みパッケージのダウンロード

ビルド済み **x86_64 Linux** パッケージ（`.deb`、`.rpm`、Arch `.pkg.tar.zst`、`.tar.gz` アーカイブ）は [GitHub Releases](https://github.com/Tenshou170/DMMGamePlayer-Native/releases) ページで公開されています。ARM64 は未サポートです。

ディストリビューションごとの依存関係やインストール手順は [ディストリビューション＆パッケージングガイド](DISTROS.ja.md) を参照してください。

### ソースからのビルド

**前提条件:**

- **Rust** `1.85+`（edition `2024`）
- **Node.js** `24+` および `npm`
- **アーキテクチャ**: x86_64 Linux のみ
- **システムライブラリ**: WebKitGTK 4.1、GTK 3、`libsoup3`、`librsvg`、`openssl`、`pkg-config`、標準 C ビルドツール、トレイアイコンを使う場合は任意で `libayatana-appindicator3`（詳細は [DISTROS.ja.md](DISTROS.ja.md) を参照）。

```bash
git clone https://github.com/Tenshou170/DMMGamePlayer-Native.git
cd DMMGamePlayer-Native
npm ci
npm run tauri build -- --no-bundle
```

ホットリロード付きローカル開発:

```bash
npm run tauri dev
```

## Nix / NixOS

リポジトリには `flake.nix`（`packages`、`apps`、`overlays.default`、`devShells.x86_64-linux.default` を定義）および `default.nix`、`shell.nix` が含まれています。

### バイナリキャッシュ（Cachix）

リリースワークフローでビルドされた `x86_64-linux` ストアパスを Cachix から取得できます:

- **Substituter:** `https://dmmgp-native.cachix.org`
- **公開鍵:** `dmmgp-native.cachix.org-1:MdoXkHNB4+iY5ANs0tfvDZMsnnLyK/D3Y9dRF+PzH6M=`

```bash
cachix use dmmgp-native
```

`/etc/nixos/configuration.nix`（または `~/.config/nix/nix.conf`）での設定例:

```nix
nix.settings = {
  extra-substituters = [ "https://dmmgp-native.cachix.org" ];
  extra-trusted-public-keys = [
    "dmmgp-native.cachix.org-1:MdoXkHNB4+iY5ANs0tfvDZMsnnLyK/D3Y9dRF+PzH6M="
  ];
};
```

### Flakes でのビルド・実行・開発

```bash
# 直接実行（x86_64-linux）
nix run github:Tenshou170/DMMGamePlayer-Native

# ローカルビルド
nix build

# 開発シェルに入る（`nix develop` と `nix-shell` の両方に対応）
nix develop
```

## ドキュメント

| トピック | English | 日本語 |
| :--- | :--- | :--- |
| 概要 | [README.md](../README.md) | **README.ja.md** |
| ディストリビューション・パッケージ・Nix | [DISTROS.md](DISTROS.md) | [DISTROS.ja.md](DISTROS.ja.md) |
| Linux ランタイム・Proton・CLI | [LINUX-RUNTIME.md](LINUX-RUNTIME.md) | [LINUX-RUNTIME.ja.md](LINUX-RUNTIME.ja.md) |
| アーキテクチャ・IPC | [ARCHITECTURE.md](ARCHITECTURE.md) | [ARCHITECTURE.ja.md](ARCHITECTURE.ja.md) |

## ライセンスと著作権

- 本リポジトリのソースコードは [MIT License](../LICENSE) の下で提供されています。
- サードパーティ製依存ライブラリおよびブランドアセットに関する表記は [THIRD-PARTY-NOTICES.ja.md](THIRD-PARTY-NOTICES.ja.md)（[English](../THIRD-PARTY-NOTICES.md)）に記載されています。
- 含まれる商標、ロゴ、ブランドアセットの権利は **合同会社DMM.com**、**合同会社EXNOA**、**株式会社デジタルコマース** を含む各権利者に帰属します。
