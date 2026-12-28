export interface RunnerInfo {
  name: string;
  runner_type: string;
  path: string;
  is_proton: boolean;
  wow64_supported: boolean;
}

export type ProtonSourceId =
  | "proton-ge"
  | "dw-proton"
  | "proton-cachyos"
  | "proton-cachyos-v3"
  | "proton-wineland"
  | "proton-wineland-v3"
  | "proton-wineland-wow64";

export type ProtonReleaseChannel = "stable" | "preview";

export interface ProtonSourceInfo {
  id: ProtonSourceId;
  display_name: string;
  supports_preview_channel: boolean;
}

export interface ProtonRelease {
  source: ProtonSourceId;
  version: string;
  asset_url: string;
  asset_name: string;
  sha256: string | null;
  published_at: string | null;
  body: string | null;
  html_url: string | null;
}

export interface ProtonInstallProgress {
  version: string;
  phase: "downloading" | "verifying" | "extracting";
  downloaded_bytes: number;
  total_bytes: number | null;
}

export interface SavedataBackupInfo {
  filename: string;
  path: string;
  size_bytes: number;
  created_at: number;
}

/** Result of asking the installed `umu-run` for its version. */

/** Result of asking the installed `umu-run` for its version. */
export interface UmuStatus {
  available: boolean;
  path: string | null;
  version: string | null;
  error: string | null;
}

/** Direct3D translation layers registered in the prefix the selected runner uses. */

/** Direct3D translation layers registered in the prefix the selected runner uses. */
export interface D3dStatus {
  /** Prefix the answers were read from (`<prefix>/pfx` for a Proton runner). */
  prefix: string;
  /** Proton deploys its own DXVK/VKD3D-Proton on launch, so nothing has to be installed. */
  proton_managed: boolean;
  dxvk: boolean;
  vkd3d: boolean;
}

/** Result of deleting and rebuilding a prefix. */

/** Result of deleting and rebuilding a prefix. */
export interface PrefixReset {
  prefix: string;
  /** True when the new prefix is already initialised; Proton/UMU build theirs on the next launch. */
  initialized: boolean;
}

/** Runtime facts for the 診断 section. Never carries the session token. */
export interface LinuxRuntimeDiagnostics {
  session_type: string;
  desktop_environment: string;
  display_server: string;
  x11_display_configured: boolean;
  wayland_display_configured: boolean;
  gpu_vendors: string[];
  vulkan: "available" | "unavailable" | "tool_missing" | "timed_out" | "probe_failed";
  notification_portal: boolean;
  game_mode_portal: boolean;
  gamemode_available: boolean;
  mangohud_available: boolean;
  gamescope_available: boolean;
  winetricks_available: boolean;
  loader_32bit_available: boolean;
}

/** Runtime facts for the 診断 section. Never carries the session token. */
export interface DiagnosticsReport {
  app_version: string;
  runner: string;
  prefix: string;
  proton_managed: boolean;
  wow64_supported: boolean;
  dxvk: boolean;
  vkd3d: boolean;
  umu_version: string | null;
  linux: LinuxRuntimeDiagnostics;
  log_file: string;
  config_dir: string;
  state_dir: string;
  cache_dir: string;
  data_dir: string;
}

/** Native tray menu text. Sent from the frontend so it follows the locale catalog. */
/** Native chrome the desktop draws, not the webview (portal folder picker, inhibit reason). */

/** Native tray menu text. Sent from the frontend so it follows the locale catalog. */
/** Native chrome the desktop draws, not the webview (portal folder picker, inhibit reason). */
export interface PortalLabels {
  install_folder_title: string;
  accept: string;
  download_reason: string;
}

export interface TrayRecentGame {
  product_id: string;
  title: string;
}

export interface TrayMenuLabels {
  show: string;
  mygames: string;
  store: string;
  settings: string;
  quit: string;
  recent_games?: TrayRecentGame[];
}

export interface PerformanceOptions {
  gamemode: boolean;
  mangohud: boolean;
  gamescope: boolean;
  gamescope_width: number;
  gamescope_height: number;
  gamescope_fps: number;
  gamescope_fullscreen: boolean;
  fps_limit: number;
  hdr: boolean;
  wayland: boolean;
  wow64: boolean;
}

export interface RunnerSettings {
  selected_runner_path: string;
  default_wine_prefix: string;
  custom_wrapper: string;
  extra_env: Record<string, string>;
  performance_options: PerformanceOptions;
  discord_rich_presence_enabled: boolean;
  /** Launch Proton through `umu-run` when it is installed (recommended). */
  use_umu: boolean;
  /** Remembered folder for new installs; empty means the default games directory. */
  default_install_root: string;
  /** Hide the launcher window once a game has started. */
  hide_window_after_launch: boolean;
  /** The first-launch wizard ran once (or was skipped). */
  onboarding_complete: boolean;
  /** 閉じるボタンでトレイに格納: closing the window keeps the launcher in the tray. */
  close_to_tray: boolean;
  /** 起動時はトレイに格納: start without showing the main window. */
  start_hidden: boolean;
  /** Login autostart through the XDG autostart entry. */
  autostart_enabled: boolean;
  /** 起動時の表示: `mygames` | `store` | `gamelist` | `subscription`. */
  default_page: "mygames" | "store" | "gamelist" | "subscription";
  /** Skip the 18+ age gate confirmation when switching to FANZA GAMES. */
  skip_fanza_warning?: boolean;
  /** In-app UI theme (`light` | `dark` | `system`), independent of GTK/Qt theming. */
  theme?: "light" | "dark" | "system";
  /** Download speed limit in KiB/s (`0` or omitted = unlimited). */
  download_speed_limit_kbps?: number;
  /** Hide launch-popup promotional notices locally. */
  hide_launch_advertisements?: boolean;
}

export interface LibraryViewPreferences {
  floor: "all" | "general" | "adult";
  format: "downloads" | "browser";
  install_state: "all" | "installed" | "uninstalled";
  update_only: boolean;
  favorite_only: boolean;
  sort: "recent" | "title" | "playtime";
}

export interface DownloadProgress {
  product_id: string;
  title: string;
  current_file: string;
  current_file_index: number;
  total_files: number;
  downloaded_bytes: number;
  total_bytes: number;
  percentage: number;
  speed_mbps: number;
  is_paused: boolean;
  is_finished: boolean;
  error: string | null;
  /**
   * `downloading` | `paused` | `finished` | `cancelled` | `failed`; the bar translates these.
   * `failed` carries the reason in `error` so the row can offer 再試行.
   */
  status: "downloading" | "paused" | "finished" | "cancelled" | "failed";
}

/**
 * An unfinished install persisted under `$XDG_STATE_HOME/dmmgp-native` and replayed on launch.
 * Mirrors `SavedDownload` in `src-tauri/src/download_commands.rs`.
 */
export interface SavedDownload {
  product_id: string;
  title: string;
  game_type: string;
  install_path_override: string | null;
  create_shortcut: boolean;
  add_to_menu: boolean;
  launch_after: boolean;
}

/** Abridged product row from `/v5/activate/confirm` (payload shapes vary by kind). */

/** Abridged product row from `/v5/activate/confirm` (payload shapes vary by kind). */
export interface ActivationProduct {
  title: string | null;
  product_id: string | null;
  image_url: string | null;
}

export interface ActivationConfirm {
  activation_code: string;
  products: ActivationProduct[];
}

/** Where a game's freedesktop shortcuts currently are (see `desktop_entry.rs`). */

/** Where a game's freedesktop shortcuts currently are (see `desktop_entry.rs`). */
export interface GameShortcutState {
  in_menu: boolean;
  on_desktop: boolean;
  menu_path: string | null;
  desktop_path: string | null;
  desktop_dir: string | null;
}

export interface GameCustomConfig {
  product_id: string;
  install_path: string | null;
  launch_executable_path?: string | null;
  runner_path: string | null;
  wine_prefix: string | null;
  custom_wrapper: string | null;
  extra_env: Record<string, string>;
  /** Per-game runtime performance settings; null inherits the global settings. */
  performance_options?: PerformanceOptions | null;
  /** Run on the discrete GPU on hybrid systems. */
  discrete_gpu: boolean;
  /** Version recorded when the last download/update finished. */
  installed_version?: string | null;
  /** Cumulative local playtime in seconds tracked across launches from this client. */
  playtime_seconds?: number;
  /** Unix epoch seconds when this game was last launched from this client. */
  last_played_at?: number | null;
}

export interface VerifyResult {
  total_files: number;
  ok_files: number;
  missing_files: string[];
  size_mismatch_files: string[];
}

export interface ParsedDmmUri {
  raw_uri: string;
  action: string;
  product_id: string | null;
  game_type: string | null;
  is_adult: boolean;
  floor_type: string | null;
  auth_code: string | null;
  target_url: string | null;
}
