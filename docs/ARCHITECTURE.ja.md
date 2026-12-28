# アーキテクチャ

[English](ARCHITECTURE.md) | 日本語

DMM Game Player (Native) は、SvelteKit・Rust・Tauri 2 で構築された x86_64 Linux デスクトップアプリケーションです。フロントエンドはシステム WebKitGTK 上で動作する静的バンドルで、型付き Tauri コマンドとイベントを通じてネイティブ機能と連携します。

```text
SvelteKit UI
    ├── routes/+page.svelte: アプリシェルをマウント
    ├── routes/AppShell.svelte: 状態管理・ナビゲーション・トレイ同期
    ├── components/: 各機能ビュー・ダイアログ・起動設定
    ├── lib/api.ts: フロントエンド唯一の Tauri コマンド境界
    └── lib/types/・lib/locales/（en / ja / zh）
             │ invoke / events
             ▼
Rust + Tauri
    ├── dmm_api/: 認証済み DMM v5 サービスクライアント（Electron/45.8.0）
    ├── *_commands.rs: 設定・ダウンロード・API・ランナーのコマンド群
    ├── runner / proton_catalog / umu / wine_env / gpu / d3d: Proton 実行環境
    ├── downloader: レジューム・検証対応のインストールキュー
    ├── cli / steam_shortcut / desktop_entry / discord_presence / portal
    └── paths / storage / logging: XDG パスと構造化ログ
```

## フロントエンド

- `src/routes/+page.svelte` が `src/routes/AppShell.svelte` をマウントし、画面遷移、起動処理、状態共有、トレイの最近プレイしたゲーム同期を統括します。
- `src/lib/app-shell/` には UI 状態マイグレーション、カタログフィルタ、ダウンロード表示、ミッション補助、リンク処理、通知、コンテキストメニューなどの純粋関数を分離しています。
- `src/lib/components/` にはストア、カタログ、ライブラリ、ブラウザゲーム、ミッション、通知、ダウンロード、アカウント、設定、起動オプション（`LaunchPerformanceOptions.svelte`、`EnvPresets.svelte`、`PrefixTools.svelte`）を配置しています。
- `src/lib/api.ts` はフロントエンド唯一の Tauri `invoke` 境界です。
- `src/lib/types/` は DTO 型定義、`src/lib/types.ts` は公開バレルです。
- `src/lib/locales/` は英語・日本語・簡体字中国語のメッセージカタログを管理します。
- `src/lib/html.ts` はサービス提供 HTML をサニタイズし、`src/lib/dmm-link-router.ts` は内部リンク、`src/lib/modal-stack.svelte.ts` はモーダルの重なり順を制御します。

## Rust と Tauri

- `src-tauri/src/dmm_api/` に認証（`POST /v5/loginrecord` 含む）、カタログ、デバイス、利用規約、ゲーム（`POST /v5/gametype`）、初期画面（`POST /v5/initviews/viewable`）、インストール、クライアントバージョン同期、ライブラリ、ミッション、通知、商品詳細（`/v5/detail/{buttoninfo,links,actions,dlc}` 含む）、ストア、型定義を収録しています。
- `src-tauri/src/api_commands.rs`、`config_commands.rs`、`download_commands.rs`、`runner_commands.rs` でコマンドをドメイン別に分割しています。
- `src-tauri/src/downloader.rs` はキュー管理、進捗、一時停止・再開、キャンセル、速度制限、整合性検証、再起動後の状態復元を担当します。
- `src-tauri/src/runner.rs`、`umu.rs`、`wine_env.rs`、`gpu.rs`、`d3d.rs` は Proton 環境の解決・起動、予約環境変数保護、Wayland / HDR / FPS 上限設定、初期化済みプレフィックスへの vkd3d DLL・フォント・ICU 補完を行います。
- `src-tauri/src/proton_catalog.rs` はオンラインの x86_64 Proton リリース（GE-Proton、DWProton、Proton-CachyOS、Proton-Wineland）を取得し、Steam の `compatibilitytools.d` ではなく `<data>/runners/` 配下に配置します。
- `src-tauri/src/runner_commands.rs` はセーブデータのローテーション付きバックアップ／復元、`run_file_in_prefix`（`.exe` / `.bat` / `.cmd` / `.msi` / `.reg`）、および `src-tauri/src/steam_shortcut.rs` 経由の Steam ショートカット出力も担当します。
- `src-tauri/src/cli.rs` は内蔵 CLI・Unix ソケット IPC コントローラ（`status`、`auth`、`list-games`、`list-browser-games`、`install`、`launch`、`stop`、`uninstall`、`handle-protocol`、`logs`、`notifications`、`show`、`hide`、`navigate`、`quit`）を提供します。
- `src-tauri/src/discord_presence.rs` は任意の Discord Rich Presence、`src-tauri/src/linux_diagnostics.rs` はセッション情報、GPU/Vulkan、ポータル、32bit ローダー、各ラッパーツール（`gamemoderun`、`mangohud`、`gamescope`、`winetricks`）を診断します。
- `src-tauri/src/paths.rs`、`storage.rs`、`logging.rs` は XDG パス、原子的 JSON 保存、構造化ローテーションログを管理します。

## フロントエンド・バックエンド契約

`scripts/check-tauri-api.mjs` がコマンド登録を、`scripts/check-type-contract.mjs` が Rust 構造体と TypeScript 型の整合性を検証します。どちらも `npm run check` で実行されます。

> [!IMPORTANT]
> コマンド引数の変換や型マッピングは API 境界に集約し、UI コンポーネントへ重複実装しないでください。

## DMM サービス互換性

本アプリは Linux 上で動作しますが、通信契約は公式 Windows クライアント（`DMMGamePlayer5-Win/5.5.30 Electron/45.8.0`）に準拠しています。`user_os: "win"` や指定ヘッダーはリモートプロトコルの一部であり、ホスト OS 情報はローカル診断でのみ扱います。

> [!WARNING]
> エンドポイントのペイロードは厳格な場合があります。必要なフィールドのみを送信し、サーバー側の値を推測・生成しないでください。

## ブラウザゲームウィンドウ

ブラウザゲームはアプリ共通の WebKit データディレクトリを使う専用 `WebviewWindow` で起動し、DMM のログインセッションを共有します。ログイン画面は `dmmgameplayer://` コールバックを捕捉し、ブラウザゲーム画面は終了時にプレイ時間を記録します。Linux では WebKit コンテンツプロセスのクラッシュ／OOM 終了時にバックオフとクールダウン付きで自動再読み込みを行います。

## 状態とファイル

`src-tauri/src/paths.rs` が `dmmgp-native` 配下の XDG ディレクトリを解決します:

| データ | 既定の保存先 | 用途 |
|---|---|---|
| 設定 | `~/.config/dmmgp-native/` | 設定、認証セッション、デバイス・ゲーム別設定 |
| 状態 | `~/.local/state/dmmgp-native/` | 構造化ログ、再起動をまたぐダウンロード状態 |
| キャッシュ | `~/.cache/dmmgp-native/` | 再生成可能なストア情報キャッシュ |
| データ | `~/.local/share/dmmgp-native/` | インストール済みゲーム、Proton プレフィックス、セーブバックアップ、ローカル `runners/` |

JSON 書き込みは原子的で、機密ファイルは権限を制限します。破損した設定は隔離し、新しいスキーマは旧ビルドからの上書きを防ぎます。

## プラットフォームとライセンスの境界

ホストアプリは x86_64 Linux 向けで、Windows ゲームは Proton で動作します。アプリ内課金、DMM ポイント決済、バスケット・チェックアウト、Windows 向け外部モジュールインストーラーは意図的に利用できません。

> [!CAUTION]
> 一部の DMM ブランドアセットはサードパーティの権利物であり、本プロジェクトの MIT License の対象外です。[THIRD-PARTY-NOTICES.ja.md](THIRD-PARTY-NOTICES.ja.md) を参照してください。公式クライアント本体や解析資料はソースアーカイブに含めません。

## 開発チェック

```sh
npm run check:metadata
npm run check
npm run check:locales
npm run format:check
npm run test:fanza-links
npm run test:locale-smoke
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```
