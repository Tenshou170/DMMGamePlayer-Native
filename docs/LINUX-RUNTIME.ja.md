# Linux ランタイム挙動

[English](LINUX-RUNTIME.md) | 日本語

DMM Game Player (Native) は x86_64 Linux デスクトップアプリケーションです。ブラウザゲームは WebKitGTK ウィンドウで動作し、ダウンロード型の Windows ゲームは Proton 経由で起動します。互換性はゲーム、Proton バージョン、グラフィックス環境に依存します。

> [!IMPORTANT]
> Proton は同梱されません。内蔵 Proton カタログ（`~/.local/share/dmmgp-native/runners/`）、Steam Proton、GE-Proton、または `umu-run` を使用して Windows ゲームを起動してください。

## ブラウザゲーム

所有ブラウザゲームは DMM が返すプレイ URL を使い、アプリの WebKit データディレクトリを共有する専用 `WebviewWindow` で起動します。ログインウィンドウは `dmmgameplayer://` コールバックを処理し、ブラウザゲームウィンドウは DMM ドメインのポップアップをアプリ内で開き、その他はシステムブラウザへ渡して終了時にプレイ時間をローカル記録します。Linux では WebKit コンテンツプロセスのクラッシュ／OOM 終了時にバックオフとクールダウン付きで自動再読み込みします。

## ダウンロード型 Windows ゲームと Proton

インストール済みタイトルでは実行ファイルとゲーム別設定を解決し、予約環境変数（`WINEPREFIX`、`PROTONPATH`、`GAMEID`、`STEAM_COMPAT_*`、`UMU_ID`、`DMMGP_GAME_ID` など）を保護したうえで、`umu-run`（利用可能かつ有効時）または Proton 直接起動でゲームを開始します。

ランナー探索の順序:
1. ローカル管理ディレクトリ `$XDG_DATA_HOME/dmmgp-native/runners/proton/`（`ge`、`dwproton`、`cachyos`、`cachyos-v3`、`wineland`、`wineland-v3`、`wineland-wow64`、`custom`）。
2. ネイティブ／Flatpak Steam ライブラリ（`compatibilitytools.d`、`steamapps/common`）およびシステムディレクトリ（`/usr/share/steam`、`/usr/local/share/steam`、`/run/current-system/sw/share/steam`）。

`proton_catalog.rs` 経由で取得したオンライン Proton リリースは、ステージング展開と SHA-256 検証（提供時）を経て `$XDG_DATA_HOME/dmmgp-native/runners/` に配置され、Steam の `compatibilitytools.d` は変更しません。

### パフォーマンス・表示設定

- **ラッパー**: GameMode（`gamemoderun`）、MangoHud（`mangohud`）、Gamescope（`-W`、`-H`、`-r`、`-f`）。未導入のツールは UI 上で無効化・表示されます。
- **ネイティブ Wayland**: `PROTON_ENABLE_WAYLAND=1`、`WINE_USE_EGL=1`、`WINE_DISABLE_FULLSCREEN_HACK=1`、`PROTON_USE_XALIA=0`、`PROTON_NO_STEAMINPUT=1` を設定し、`DISPLAY` を解除します。
- **HDR**: Gamescope またはネイティブ Wayland 有効時に `DXVK_HDR=1` と `ENABLE_GAMESCOPE_WSI=1` を設定します。
- **フレームレート上限**: Gamescope を使わずに `DXVK_CONFIG`（`dxgi.maxFrameRate` / `d3d9.maxFrameRate`）と `VKD3D_FRAME_RATE` を適用します。
- **GPU 選択**: ハイブリッド GPU オフロード（NVIDIA PRIME / `DRI_PRIME`）と NixOS の Vulkan ICD パス探索（`/run/opengl-driver*`、`/run/current-system/sw/share/vulkan/icd.d`）に対応します。

### 実行中ゲームの停止

起動したゲームには `DMMGP_GAME_ID=<product_id>` を付与します。`dmmgp-native stop <PRODUCT_ID>` を実行すると `/proc/*/environ` から対象プロセスを検索し、`SIGTERM` から `SIGKILL` へ段階的に停止します。

## プレフィックスツール・セーブデータ・ショートカット

- Proton は DXVK / VKD3D-Proton を独自に管理するため、重複インストールは行いません。
- 初期化済み Proton プレフィックスには Proton ランタイムから vkd3d DLL、フォント、ICU ファイルのシンボリックリンクを補完します。
- 新規またはリセット直後のプレフィックスで Winetricks・WebView2・任意ファイルを実行する前に、必要に応じて `pfx/` ツリーを初期化します。
- `run_file_in_prefix` により、ゲームプレフィックス内で `.exe` / `.bat` / `.cmd` / `.msi` / `.reg` を実行できます。
- セーブデータバックアップは `drive_c/users` を `$XDG_DATA_HOME/dmmgp-native/savedata-backups/<product_id>/` に保存し、最新 10 件へ自動ローテーションします。`list_savedata_backups` / `restore_prefix_savedata` で一覧・復元が可能です。
- デスクトップショートカット（`.desktop`）および Steam 非 Steam ショートカット（`shortcuts.vdf`、`export_steam_shortcut`）は `dmmgp-native launch <PRODUCT_ID>` 経由で起動します。

> [!CAUTION]
> プレフィックスのリセットは内容を削除します。ローカルセーブを残したい場合は先にバックアップを作成してください。

## デスクトップ統合と CLI

- メインウィンドウを閉じるとシステムトレイに格納でき、トレイメニューには主要画面のほかに最近プレイしたゲーム（最大 5 件）が表示されます。
- 任意の Discord Rich Presence でプレイ中タイトルとアイコンを表示できます。
- 内蔵 CLI / Unix ソケット IPC コマンド: `status`、`auth`、`list-games`、`list-browser-games`、`install`、`launch`、`stop`、`uninstall`、`handle-protocol`、`logs`、`notifications`、`show`、`hide`、`navigate`、`quit`。
- ログイン自動起動・非表示起動は XDG autostart エントリを使用します。

## X11・XWayland・Wayland

X11 / XWayland ではゲームプロセスを実行ファイルから識別し、作品固有のウィンドウクラスを設定します。ネイティブ Wayland では一部 Proton / UMU 起動で同じ app ID が共有される場合があります。Proton 更新後の確認コマンド:

```sh
DW_PROTON_ROOT="/path/to/proton" npm run test:proton-wayland-app-id
```

## XDG ディレクトリ

| データ | XDG ディレクトリ | 内容 |
|---|---|---|
| 設定 | `$XDG_CONFIG_HOME/dmmgp-native` | 設定、認証セッション、デバイス・ゲーム別設定 |
| 状態 | `$XDG_STATE_HOME/dmmgp-native` | 構造化ログ、再起動対応ダウンロード状態 |
| キャッシュ | `$XDG_CACHE_HOME/dmmgp-native` | 再生成可能なストア情報キャッシュ |
| データ | `$XDG_DATA_HOME/dmmgp-native` | インストール済みゲーム、Proton プレフィックス、セーブバックアップ、ローカル `runners/` |

## 診断

診断画面ではセッション種別、デスクトップ環境、ディスプレイサーバー情報、GPU ベンダー、Vulkan プローブ結果、ポータル利用可否、選択ランナー／プレフィックス、`umu-run` バージョン、32bit ローダー（`ld-linux.so.2`）、ツール有無（`gamemoderun`、`mangohud`、`gamescope`、`winetricks`）、解決済み XDG パスを確認できます。
