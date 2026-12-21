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
  <img src="https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black" alt="Linux" />
  <a href="../LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue?style=flat-square" alt="MIT License" /></a>
</p>

**Tauri**、**Rust**、**SvelteKit**、**WebKitGTK** で構築された、Linux 向けのネイティブ DMM Game Player デスクトップクライアントです。

> [!NOTE]
> 本プロジェクトはコミュニティによって開発された**非公式**のオープンソースクライアントであり、公式サービスとの提携・承認・サポート関係はありません。

## 主な機能

- **ネイティブ Linux デスクトップシェル**: Tauri + WebKitGTK による軽量なクライアント。システムトレイ、`dmmgameplayer://` プロトコルハンドラ、ゲームごとのデスクトップショートカット作成に対応。
- **統合ライブラリ＆ストア**: カタログ閲覧、インストール済みゲームの管理、タイトル起動を単一のインターフェースで実行。
- **内蔵ダウンロード＆インストールパイプライン**: レジューム対応ダウンロード、チェックサム検証、アーカイブ展開、インストールキュー管理を搭載。
- **Proton 中心の Windows 互換実行**: Steam Proton、GE-Proton、`umu-run` を通じて Windows ゲームを起動。共有またはゲーム別のプレフィックス、カスタム環境変数、プレフィックス管理ツール（`winecfg`、`winetricks`、`regedit`、`taskmgr`、エクスプローラー、コマンドプロンプト）をサポート。
- **ブラウザベース認証とセッション永続化**: 内蔵 WebView によるログインフローとセッション状態の保持。
- **内蔵 CLI＆IPC コントローラ**: ターミナルから起動中のアプリ操作やゲーム起動が可能（`status`、`auth`、`list-games`、`list-browser-games`、`install`、`launch <PRODUCT_ID>`、`uninstall`、`handle-protocol`、`logs`、`notifications`、`show`、`hide`、`navigate`、`quit`）。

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

ビルド済みの x86_64 Linux パッケージ（`.deb`、`.rpm`、`.tar.gz` アーカイブ）は [GitHub Releases](https://github.com/Tenshou170/DMMGamePlayer-Native/releases) ページから入手できます。ARM64 はサポートしていません。

ディストリビューションごとの実行時依存関係やインストール手順については [ディストリビューション＆パッケージングガイド](DISTROS.ja.md) を参照してください。

### ソースからのビルド

**前提条件:**

- **Rust** `1.85+`（edition `2024`）
- **Node.js** `24+` および `npm`
- **アーキテクチャ**: x86_64 Linux のみ。ARM64 はサポートしていません。
- **Tauri Linux システム依存パッケージ**: WebKitGTK 4.1、GTK 3、`libsoup3`、`librsvg`、`openssl`、`pkg-config`、標準 C ビルドツール（各ディストリのパッケージ一覧は [ディストリビューション＆パッケージングガイド](DISTROS.ja.md) を参照してください）。AppIndicator は任意で、対応デスクトップ環境でトレイアイコンを使う場合のみ必要です。

```bash
git clone https://github.com/Tenshou170/DMMGamePlayer-Native.git
cd DMMGamePlayer-Native
npm ci
npm run tauri build -- --no-bundle
```

このコマンドはディストリビューション用パッケージを作成せず、アプリケーションをビルドします。`.deb`、`.rpm`、Arch パッケージ、またはインストール可能な tarball を作成する場合は、[ディストリビューション＆パッケージングガイド](DISTROS.ja.md)を参照してください。

ホットリロード付きローカル開発の起動:

```bash
npm run tauri dev
```

## Nix / NixOS

リポジトリには再現可能なパッケージビルド用の `flake.nix` と、開発依存関係を提供する別の `shell.nix` が含まれています。

### バイナリキャッシュ（Cachix）

公開 Cachix キャッシュを設定しています。一致するストアパスがアップロード済みの場合、Tauri や Rust 依存関係をソースからビルドせずに利用できます。キャッシュの内容は手動実行するキャッシュワークフローに依存します。一致するパスがない場合はソースからビルドします。

- **Substituter:** `https://dmmgp-native.cachix.org`
- **公開鍵:** `dmmgp-native.cachix.org-1:MdoXkHNB4+iY5ANs0tfvDZMsnnLyK/D3Y9dRF+PzH6M=`

Cachix CLI を使用する場合:

```bash
cachix use dmmgp-native
```

`/etc/nixos/configuration.nix`（または `~/.config/nix/nix.conf`）で設定する場合:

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

# ローカルでパッケージをビルド
nix build

# shell.nix を使って開発シェルに入る（Rust、Node.js、WebKitGTK、pkg-config など）
nix-shell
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
