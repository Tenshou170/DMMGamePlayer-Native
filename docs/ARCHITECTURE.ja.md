# アーキテクチャ

[English](ARCHITECTURE.md) | 日本語

DMM Game Player (Native) は SvelteKit、Rust、Tauri で構成される Linux デスクトップアプリケーションです。静的フロントエンドをシステム標準の WebKitGTK で表示し、Tauri コマンドとイベントを通じてネイティブ機能と連携します。

```text
SvelteKit UI
    ├── routes/+page.svelte: アプリシェルをマウント
    ├── routes/AppShell.svelte: アプリ状態とナビゲーション
    ├── components/: 機能別ビューとダイアログ
    ├── lib/api.ts: 型付き Tauri コマンド境界
    └── lib/types / locales
             │ invoke / events
             ▼
Rust + Tauri
    ├── dmm_api/: 認証済み DMM サービスクライアント
    ├── commands: フロントエンド向け操作
    ├── downloader / runner: インストールとゲームプロセス
    ├── storage / paths: 永続状態
    └── Linux デスクトップ統合
```

## フロントエンド

- `src/routes/+page.svelte` は `src/routes/AppShell.svelte` をマウントし、AppShell がナビゲーション、起動処理、画面横断状態、データ読み込みを統括します。
- `src/lib/app-shell/` にシェルから分離した純粋ヘルパー（UI 状態の移行、カタログフィルター、ダウンロード表示、ミッション、リンク、コンテキストメニュー）があります。
- `src/lib/components/` にストア、カタログ、ライブラリ、ブラウザゲーム、ミッション、通知、ダウンロード、アカウント、設定の UI があります。
- `src/lib/api.ts` は唯一の Tauri `invoke` 境界です。コンポーネントから直接 `invoke` を呼び出さず、型付きラッパーを利用します。
- `src/lib/types/` はフロントエンド DTO を定義し、`src/lib/types.ts` が公開バレルです。
- `src/lib/locales/` は英語・日本語・簡体字中国語の翻訳カタログで、UI とバックエンドエラーが記号キーを共有します。
- `src/lib/html.ts` はサービス提供 HTML をサニタイズし、`src/lib/dmm-link-router.ts` は DMM 内部リンクを処理します。`src/lib/modal-stack.svelte.ts` はモーダルの重なり順を管理します。
- `src/app.css` にテーマトークンと共通 UI スタイルを集約します。

ストアの棚は並列で読み込みます。遊び放題の共通データはストア画面と遊び放題画面で進行中のリクエストを共有します。個別リクエストが失敗しても、利用可能なキャッシュを表示します。

## Rust と Tauri

- `src-tauri/src/dmm_api/` に認証、カタログ、デバイス、ゲーム、ライブラリ、ミッション、通知、商品、ストア、通信型の各モジュールがあります。
- `src-tauri/src/api_commands.rs` はサービス操作を公開します。設定、ダウンロード、ランナーのコマンドは `config_commands.rs`、`download_commands.rs`、`runner_commands.rs` に分かれています。
- `src-tauri/src/downloader.rs` はインストールキュー、進捗、一時停止・再開、キャンセル、速度制限、ファイル検証、再起動後のキュー復元を担当します。
- `src-tauri/src/runner.rs`、`umu.rs`、`wine_env.rs` は Proton 環境を解決・起動します。ゲーム別設定、プレフィックス起動調停、UMU、ウィンドウ識別もランナー関連モジュールが担当します。
- `src-tauri/src/paths.rs` と `storage.rs` は XDG パスと永続設定・状態を管理します。
- `src-tauri/src/cli.rs` は内蔵 CLI および Unix ソケット IPC コントローラ（`status`、`auth`、`list-games`、`list-browser-games`、`install`、`launch`、`uninstall`、`handle-protocol`、`logs`、`notifications`、`show`、`hide`、`navigate`、`quit`）を提供し、デスクトップエントリ、URI 処理、ポータル、自動起動、トレイ、診断と連携します。

## フロントエンド・バックエンド契約

`scripts/check-tauri-api.mjs` がフロントエンドラッパーと Rust ハンドラ登録のコマンド名を照合します。`scripts/check-type-contract.mjs` は共有 Rust 構造体と TypeScript インターフェースのフィールドを比較します。`npm run check` は両方の契約チェックを Svelte 診断とともに実行し、`npm run format:check` は Prettier で TypeScript/スクリプトの整形を確認します。

> [!IMPORTANT]
> コマンド引数のマッピングやリクエスト・レスポンス変換は API 境界へ集約してください。UI コンポーネントにバックエンドのコマンド対応を重複させないでください。

Tauri コマンドは型付き値または構造化エラーを返します。翻訳キーと変数値を分離し、フロントエンドでローカライズします。

## DMM サービス互換性

本アプリは Linux 上で動作しますが、サービス契約は公式 Windows クライアントに準拠します。`user_os: "win"` などのクライアント識別フィールドや指定されたリクエストヘッダーは、サービスプロトコルの一部です。ホスト OS はローカル診断で別途扱います。

> [!WARNING]
> エンドポイントのペイロード仕様は厳格な場合があります。必要なフィールドのみを送信し、UI が依存する応答は型付きモデルでパースしてください。サーバー由来の値を推測で補わないでください。

認証 API は保存されたアカウントセッションを使用します。セッションは通常設定と分けて保存し、ファイル権限を制限します。

## ブラウザゲームウィンドウ

所有ブラウザゲームは DMM サービス API から一覧を取得し、API が返すプレイ URL を使用して起動します。バックエンドは URL が DMM ドメインであることを検証してから専用の Tauri `WebviewWindow` を作成します。ログイン画面とゲーム画面はアプリ共通の WebKit データディレクトリを使用し、DMM のサインイン状態を共有します。

> [!NOTE]
> ゲームウィンドウは独立したネイティブウィンドウですが、認証プロファイルは分離されていません。共通 WebKit ストアは DMM サービス用です。

ログインウィンドウは `dmmgameplayer://` コールバックを捕捉します。ブラウザゲームウィンドウを閉じるとローカルプレイ時間を記録し、フロントエンドへ更新イベントを送ります。Linux では WebKit のコンテンツプロセスがクラッシュまたはメモリ制限で終了した場合、バックオフと再発時のクールダウンを設けて WebView を再読み込みします。DMM ドメインのポップアップはアプリ内で開き、それ以外の HTTP(S) ポップアップは外部ブラウザへ渡します。

## 状態とファイル配置

`src-tauri/src/paths.rs` が `dmmgp-native` 配下の XDG ディレクトリを解決します。

| データ | 既定の配置場所 | 用途 |
|---|---|---|
| 設定 | `~/.config/dmmgp-native/` | アプリ設定、アカウントセッション、デバイス・ゲーム別設定 |
| 状態 | `~/.local/state/dmmgp-native/` | ログ、再起動後に復元するダウンロード状態 |
| キャッシュ | `~/.cache/dmmgp-native/` | 再生成可能なストアスナップショット |
| データ | `~/.local/share/dmmgp-native/` | インストール済みゲーム、Wine / Proton プレフィックス |

JSON はアトミックに書き込みます。機密ファイルは現在のユーザーのみにアクセスを制限し、破損した設定は隔離して通知します。新しいスキーマのファイルは古いバージョンから上書きされないよう保護されます。

## プラットフォームとライセンス境界

ホストアプリは Linux 向けで、Windows ゲームは Wine / Proton を通して起動します。アプリ内購入、DMM ポイント決済、バスケット・チェックアウト、Windows 向け外部モジュールインストーラーは意図的に利用できません。

> [!CAUTION]
> 一部の DMM ブランド画像はサードパーティ素材で、本プロジェクトの MIT ライセンス対象外です。[サードパーティ通知](../THIRD-PARTY-NOTICES.md)をご確認ください。公式クライアントのバンドルやローカルのリバースエンジニアリング資料はソースアーカイブに含まれません。

## 開発用チェック

```sh
npm run check
npm run check:locales
npm run check:metadata
npm run format:check
npm run test:locale-smoke
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

Lint-Sanitization CI ワークフローではフロントエンド、ロケール、メタデータ、Playwright、整形、Clippy、Rust テストを実行します。
