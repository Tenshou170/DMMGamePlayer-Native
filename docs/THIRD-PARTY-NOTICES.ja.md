# サードパーティ通知

[English](../THIRD-PARTY-NOTICES.md) | **日本語**

本リポジトリのオリジナルソースコードは [MIT License](../LICENSE) の下でライセンスされています。このライセンスは、サードパーティの商標、ブランドアセット、リモートサービス上のコンテンツ、外部ランタイムツール、および依存ソフトウェアに対する権利を付与するものではありません。

## 商標とブランドアセット

本リポジトリには、互換性および UI 表示のために一部のサービス識別用アイコンやロゴが含まれています:

- `static/favicon.png`
- `static/dmm-assets/images/games_logo.png`
- `src-tauri/icons/` 配下のアプリケーションアイコン（ファビコンから生成）

これらのアセットは MIT License の**対象外**であり、各権利者に帰属します:

- **DMM** および **DMM.com** の名称、ロゴ、関連商標は **合同会社DMM.com** に帰属します。
- **DMM GAMES** および **DMM GAME PLAYER** の名称、商標、プラットフォームアセットは **合同会社EXNOA** に帰属します。
- **FANZA** および **FANZA GAMES** の名称、商標、成人向けサービスアセットは **株式会社デジタルコマース** および **合同会社EXNOA** に帰属します。

これらの企業による提携、承認、または支援を示すものではありません。

## リモートコンテンツとゲームアセット

実行時にリモートサービスから取得されるゲームタイトル、ストア情報、サムネイル、説明文、インストーラー、その他のメディアの権利は、それぞれのパブリッシャーおよび権利者に帰属します。公式 DMM クライアントバイナリ、ゲームインストーラー、およびローカルの解析資料は本リポジトリには含まれません。

## オープンソース依存関係

本プロジェクトは `npm`（`package-lock.json`）および `Cargo`（`src-tauri/Cargo.lock`）で管理されるオープンソースパッケージに依存しています。各依存パッケージには、それぞれの開発元が付与したライセンスが適用されます。

### 主な Rust / Cargo 依存関係（`src-tauri/Cargo.toml`）

- **Tauri**（`tauri`、`tauri-build`、`tauri-plugin-opener`、`tauri-plugin-single-instance`）— Apache-2.0 / MIT
- **非同期処理・ネットワーキング**（`tokio`、`reqwest`、`futures-util`）— MIT / Apache-2.0
- **シリアライズ・ユーティリティ**（`serde`、`serde_json`、`base64`、`md-5`、`dirs`、`log`、`time`）— MIT / Apache-2.0
- **Linux デスクトップ連携・バイナリ解析**（`ashpd`、`libc`、`x11rb`、`image`、`pelite`）— MIT / Apache-2.0

### 主なフロントエンド・ビルド依存関係（`package.json`）

- **Svelte / SvelteKit**（`svelte`、`@sveltejs/kit`、`@sveltejs/adapter-static`、`@sveltejs/vite-plugin-svelte`、`vite`）— MIT
- **Tauri JS バインディング**（`@tauri-apps/api`、`@tauri-apps/cli`、`@tauri-apps/plugin-opener`）— Apache-2.0 / MIT
- **HTML サニタイズ**（`dompurify`）— Apache-2.0 / MPL-2.0

## 外部ランタイムソフトウェア

Linux 上で実行時に使用されるシステムライブラリや任意の互換ツール（**GTK 3**、**WebKitGTK**、**libsoup**、**OpenSSL**、**libayatana-appindicator**、**Steam Proton**、**GE-Proton**、**umu-launcher**（`umu-run`）、**Winetricks**、**GameMode** など）は本ソースリポジトリには同梱されておらず、それぞれのアップストリームライセンスに従います。
