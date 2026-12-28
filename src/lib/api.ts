// Typed wrappers around the Rust command surface.
// Pages/components talk to this module instead of importing @tauri-apps/api
// directly, so the invoke names and argument casing live in exactly one place.
import { invoke } from "@tauri-apps/api/core";
import { t } from "./i18n.svelte";
import type {
  ActivationConfirm,
  BasketInfo,
  DocumentAgreementPrompt,
  GameItem,
  GameShortcutState,
  MissionCatalogData,
  MissionClaimReward,
  MissionDetail,
  MissionRewardType,
  NotificationConfig,
  PortalLabels,
  RunnerInfo,
  RunnerSettings,
  SavedDownload,
  StoreFloor,
  StoreSearchResult,
  StoreTopBanners,
  TrayMenuLabels,
  UpdateInfo,
  UserSession,
} from "./types";

function isApiError(value: unknown): value is import("./types").ApiError {
  return typeof value === "object" && value !== null && "kind" in value;
}

function notifyServiceMaintenance(): void {
  if (typeof window !== "undefined") {
    window.dispatchEvent(new Event("dmm-service-maintenance"));
  }
}

/** True when the backend reported an expired token (rc 203) rather than any other failure. */
export function isAuthExpired(error: unknown): boolean {
  return isApiError(error) && error.kind === "authExpired";
}

/**
 * Backend local errors travel as `{"localError":{"key":…,"vars":…}}` because commands
 * reject with plain strings. Returns null for anything that is not such an envelope.
 */
function localErrorText(text: string): string | null {
  if (!text.startsWith("{")) return null;
  try {
    const parsed = JSON.parse(text) as {
      localError?: { key?: string; vars?: Record<string, string> };
    };
    const local = parsed.localError;
    if (local?.key === "dmm_service_is_under_maintenance") {
      notifyServiceMaintenance();
    }
    return local?.key ? t(local.key, local.vars ?? {}) : null;
  } catch {
    return null;
  }
}

/**
 * Human-readable text for anything a command rejected with (typed ApiError or plain string).
 * Plain strings are symbolic catalog keys; unknown values fall back to the original text.
 */
export function formatApiError(error: unknown): string {
  if (typeof error === "string") {
    if (error === "dmm_service_is_under_maintenance") notifyServiceMaintenance();
    return localErrorText(error) ?? t(error);
  }
  if (!isApiError(error)) return String(error);

  switch (error.kind) {
    case "notLoggedIn":
      return t("not_logged_in");
    case "authExpired":
      return t("your_session_expired_please_sign");
    case "maintenance":
      notifyServiceMaintenance();
      return t("dmm_service_is_under_maintenance");
    case "clientVersionOutdated":
      return t("dmm_client_version_is_outdated");
    case "resultCode":
      return error.message
        ? t("failed_rc_2", {
            endpoint: error.endpoint,
            code: error.code ?? "",
            detail: error.message,
          })
        : t("failed_rc", { endpoint: error.endpoint, code: error.code ?? "" });
    case "http":
      return t("returned_http", {
        endpoint: error.endpoint,
        status: error.status ?? "",
      });
    case "transport":
      return t("can_t_reach", {
        endpoint: error.endpoint,
        detail: error.message ?? "",
      });
    case "decode":
      return t("couldn_t_parse_the_response", {
        endpoint: error.endpoint,
        detail: error.message ?? "",
      });
    default:
      return String(error);
  }
}

export const api = {
  // auth
  checkLogin: () => invoke<boolean>("check_login"),
  getUserSession: () => invoke<UserSession>("get_user_session"),
  refreshUserInfo: () => invoke<UserSession>("refresh_user_info"),
  logout: () => invoke<void>("logout"),
  getDocumentAgreementPrompt: () =>
    invoke<DocumentAgreementPrompt | null>("get_document_agreement_prompt"),
  submitDocumentAgreement: () => invoke<UserSession>("submit_document_agreement"),
  checkGameplayerAgreementRequired: () => invoke<boolean>("check_gameplayer_agreement_required"),
  agreeDocument: (documentId: string) => invoke<void>("agree_document", { documentId }),
  getAccountStartupPage: () => invoke<"mygames" | "store" | null>("get_account_startup_page"),
  setAccountStartupPage: (page: "mygames" | "store") =>
    invoke<void>("set_account_startup_page", { page }),

  // library
  getMyGames: () => invoke<GameItem[]>("get_my_games"),
  getUpdateInfos: () => invoke<UpdateInfo[]>("get_mygame_update_infos"),
  checkGameUpdate: (productId: string) =>
    invoke<import("./types").GameUpdateStatus>("check_game_update", { productId }),
  /** Returns the installed version, or `null` when the user cancelled the run. */
  updateGame: (productId: string, gameType: string) =>
    invoke<string | null>("update_game", { productId, gameType }),
  checkLauncherUpdate: () => invoke<string | null>("check_launcher_update"),
  getLauncherVersion: () => invoke<string>("get_launcher_version"),
  syncLauncherVersion: () => invoke<string | null>("sync_launcher_version"),

  getInitialUri: () => invoke<import("./types").ParsedDmmUri | null>("get_initial_uri"),
  getLoginUrl: () => invoke<string>("get_login_url"),
  issueToken: (code: string) => invoke<void>("issue_token", { code }),

  // store
  getStoreTopBanners: (isAdult: boolean) =>
    invoke<StoreTopBanners>("get_store_top_banners", { isAdult }),
  getHomeNewReleases: (isAdult: boolean) =>
    invoke<import("./types").HomeGameItem[]>("get_home_new_releases", { isAdult }),
  getHomePaidRanking: (isAdult: boolean) =>
    invoke<import("./types").HomeGameItem[]>("get_home_paid_ranking", { isAdult }),
  getFreePopularRanking: (isAdult: boolean) =>
    invoke<import("./types").HomeGameItem[]>("get_free_popular_ranking", { isAdult }),
  getFreeStartRanking: (isAdult: boolean) =>
    invoke<import("./types").HomeGameItem[]>("get_free_start_ranking", { isAdult }),
  getSubscriptionPickupGames: (isAdult: boolean) =>
    invoke<import("./types").HomeGameItem[]>("get_subscription_pickup_games", { isAdult }),
  searchStore: (params: {
    keyword: string;
    floor: StoreFloor;
    sort: number;
    page: number;
    maker?: string;
    genre?: string;
    /** `win` / `mac`; empty sends every OS. */
    os?: string;
    isAdult: boolean;
  }) => invoke<StoreSearchResult>("search_store_games", params),
  getGenreList: (isAdult: boolean) =>
    invoke<import("./types").HomeGameItem[]>("get_genre_list", { isAdult }),
  getPrerelease: (isAdult: boolean) =>
    invoke<import("./types").HomeGameItem[]>("get_prerelease_games", { isAdult }),
  preRegisterGame: (productId: string, isAdult: boolean) =>
    invoke<void>("pre_register_game", { productId, isAdult }),
  getSubscriptionRanking: (isAdult: boolean) =>
    invoke<import("./types").HomeGameItem[]>("get_subscription_ranking", { isAdult }),
  getRotationBanners: (floor: string, isAdult: boolean) =>
    invoke<import("./types").RotationBanner[]>("get_rotation_banners", { floor, isAdult }),

  // library extras
  getBrowserGames: () => invoke<import("./types").BrowserGame[]>("get_my_browser_games"),
  launchBrowserGame: (productId: string, gameType: string) =>
    invoke<string>("launch_browser_game", { productId, gameType }),
  checkGameInstalled: (productId: string) => invoke<boolean>("check_game_installed", { productId }),
  checkGamesInstalled: (productIds: string[]) =>
    invoke<string[]>("check_games_installed", { productIds }),
  getDeletedGames: () => invoke<import("./types").DeletedGame[]>("get_deleted_games"),
  restoreGame: (productId: string) => invoke<void>("restore_game", { productId }),
  confirmActivationCode: (code: string) =>
    invoke<ActivationConfirm>("confirm_activation_code", { code }),
  activateProduct: (code: string) => invoke<void>("activate_product", { code }),
  getGameShortcutState: (productId: string) =>
    invoke<GameShortcutState>("get_game_shortcut_state", { productId }),
  createGameShortcut: (params: {
    productId: string;
    title: string;
    gameType: string;
    toMenu: boolean;
    toDesktop: boolean;
  }) => invoke<string[]>("create_game_shortcut", params),
  markNotificationsRead: (ids: number[]) => invoke<number>("mark_notifications_read", { ids }),
  showDesktopNotification: (id: string, title: string, body: string) =>
    invoke<void>("show_desktop_notification", { id, title, body }),
  withdrawDesktopNotification: (id: string) =>
    invoke<void>("withdraw_desktop_notification", { id }),
  getGameAgreements: (productId: string) =>
    invoke<import("./types").GameAgreement[]>("get_game_agreements", { productId }),
  confirmGameAgreement: (productId: string, gameType: string) =>
    invoke<void>("confirm_game_agreement", { productId, gameType }),
  cancelGameAgreement: (productId: string) => invoke<void>("cancel_game_agreement", { productId }),
  getHardwareList: () => invoke<import("./types").HardwareList>("get_hardware_list"),
  sendHardwareAuthCode: () => invoke<void>("send_hardware_auth_code"),
  registerHardware: (hardwareName: string, authCode: string) =>
    invoke<void>("register_hardware", { hardwareName, authCode }),
  rejectHardware: (hardwareManageId: string) =>
    invoke<void>("reject_hardware", { hardwareManageId }),
  updateDeviceAuthenticationSetting: (enabled: boolean) =>
    invoke<void>("update_device_authentication_setting", { enabled }),
  updateStoreStartToAdult: (enabled: boolean) =>
    invoke<void>("update_store_start_to_adult", { enabled }),
  updateAllowMinimizeOnLaunch: (enabled: boolean) =>
    invoke<void>("update_allow_minimize_on_launch", { enabled }),
  updateAllowBackgroundProcess: (enabled: boolean) =>
    invoke<void>("update_allow_background_process", { enabled }),
  getLibraryViewPreferences: (accountId: string) =>
    invoke<import("./types").LibraryViewPreferences>("get_library_view_preferences", { accountId }),
  saveLibraryViewPreferences: (
    accountId: string,
    preferences: import("./types").LibraryViewPreferences
  ) => invoke<void>("save_library_view_preferences", { accountId, preferences }),
  getMissionProgressions: (isAdult: boolean) =>
    invoke<import("./types").MissionProgressions>("get_mission_progressions", { isAdult }),
  getStartupInfo: () => invoke<import("./types").StartupInfo>("get_startup_info"),
  getNotifications: () => invoke<import("./types").NotificationItem[]>("get_notifications"),
  getNotificationConfig: () => invoke<NotificationConfig>("get_notification_config"),
  updateNotificationConfig: (genre: string, allowed: number) =>
    invoke<void>("update_notification_config", { genre, allowed }),
  allowAllNotifications: () => invoke<void>("allow_all_notifications"),
  getUserRank: () => invoke<import("./types").UserRankInfo>("get_user_rank"),
  getNewItems: (floor: "free" | "paid" | "premium", isAdult: boolean) =>
    invoke<import("./types").HomeGameItem[]>("get_new_items", { floor, isAdult }),
  getRecommendGames: (
    recommendType:
      | "storeTopGeneral"
      | "storeTopAdult"
      | "storeDetailGeneral"
      | "storeDetailAdult"
      | "myGameGeneral"
      | "myGameAdult",
    limit: number,
    isAdult: boolean,
    productId?: string
  ) =>
    invoke<import("./types").HomeGameItem[]>("get_recommend_games", {
      recommendType,
      limit,
      isAdult,
      productId: productId ?? null,
    }),
  getStoreAnnouncements: (isAdult: boolean, floor = "home") =>
    invoke<import("./types").StoreAnnounceItem[]>("get_store_announcements", {
      isAdult,
      floor,
    }),
  getGenericBanners: (
    placement:
      | "launchPopup"
      | "storeTopMiddle"
      | "storeTopLower"
      | "storeTopLeft"
      | "mygameUpper"
      | "mygameLeft"
      | "missionRightNav"
      | "allHeader",
    maxDisplayCount: number,
    isAdult: boolean
  ) =>
    invoke<import("./types").GenericBanner[]>("get_generic_banners", {
      placement,
      maxDisplayCount,
      isAdult,
    }),
  optOutGenericBanner: (itemId: string) => invoke<void>("opt_out_generic_banner", { itemId }),
  getProductExtras: (productId: string, isAdult: boolean) =>
    invoke<import("./types").ProductExtras>("get_product_extras", { productId, isAdult }),
  getAppealCoupons: (productId: string | null, isAdult: boolean) =>
    invoke<import("./types").AppealCouponList>("get_appeal_coupons", { productId, isAdult }),
  acquireCoupon: (couponId: string) => invoke<boolean>("acquire_coupon", { couponId }),
  getSpecialCoupon: (isAdult: boolean) =>
    invoke<import("./types").SpecialCoupon | null>("get_special_coupon", { isAdult }),
  acquireSpecialCoupon: (couponId: string) => invoke<void>("acquire_special_coupon", { couponId }),
  /** 別タイプ商品; an empty list (or a rejection) means the title has none. */
  getRelatedProducts: (productId: string, isAdult: boolean) =>
    invoke<import("./types").RelatedProduct[]>("get_related_products", { productId, isAdult }),
  getProductDetail: (productId: string, isAdult: boolean) =>
    invoke<import("./types").ProductDetail>("get_product_detail", { productId, isAdult }),
  resolveProductWebUrl: (productId: string, title: string | null, isAdult: boolean) =>
    invoke<string | null>("resolve_product_web_url", { productId, title, isAdult }),
  getMissionHeadline: (isAdult: boolean) =>
    invoke<import("./types").MissionHeadline | null>("get_mission_headline", { isAdult }),

  // basket
  getBasket: () => invoke<BasketInfo>("get_basket"),
  addToBasket: (productId: string, isAdult: boolean) =>
    invoke<void>("add_to_basket", { productId, isAdult }),
  removeFromBasket: (productId: string, isAdult: boolean) =>
    invoke<void>("remove_from_basket", { productId, isAdult }),

  // my games flags
  setGameFavorite: (productId: string, gameType: string, isFavorite: boolean) =>
    invoke<void>("set_game_favorite", { productId, gameType, isFavorite }),
  setGameVisibility: (productId: string, gameType: string, isView: boolean) =>
    invoke<void>("set_game_visibility", { productId, gameType, isView }),
  removeGameFromMyGames: (productId: string, gameType: string) =>
    invoke<void>("remove_game_from_mygames", { productId, gameType }),
  resendSerial: (productId: string, gameType: string) =>
    invoke<void>("resend_serial", { productId, gameType }),
  /** `/v5/mygame/updateinfos` filtered to games whose installed version is behind. */
  getPendingUpdates: () => invoke<import("./types").UpdateInfo[]>("get_pending_updates"),

  // missions
  getMissionCatalog: (isAdult: boolean) =>
    invoke<MissionCatalogData>("get_mission_catalog_data", { isAdult }),
  getMissionTerms: () => invoke<import("./types").MissionTermItem[]>("get_mission_terms"),
  getMissionDetail: (missionId: string, isAdult: boolean) =>
    invoke<MissionDetail>("get_mission_detail", { missionId, isAdult }),
  getMissionCatalogDetail: (missionId: string, isAdult: boolean) =>
    invoke<MissionDetail>("get_mission_catalog_detail", { missionId, isAdult }),
  sendMissionUserAction: (actionId: string | number, actionKey: string) =>
    invoke<void>("send_mission_user_action", { actionId, actionKey }),
  /** 受取 — account-changing, so it only runs from the mission sheet's button. */
  claimMissionReward: (missionId: string, rewardType: MissionRewardType) =>
    invoke<MissionClaimReward>("claim_mission_reward", { missionId, rewardType }),
  claimMissionCatalogRewards: (isAdult: boolean) =>
    invoke<MissionClaimReward>("claim_mission_catalog_rewards", { isAdult }),

  // launch/settings
  applyLauncherUpdate: (newVersion: string) =>
    invoke<void>("apply_launcher_update", { newVersion }),
  saveSettings: (newSettings: RunnerSettings) => invoke<void>("save_settings", { newSettings }),
  selectInstallDirectory: (currentPath: string | null) =>
    invoke<string | null>("select_install_directory", { currentPath }),
  getDefaultInstallPath: (productId: string) =>
    invoke<string>("get_default_install_path", { productId }),
  getGameConfig: (productId: string) =>
    invoke<import("./types").GameCustomConfig>("get_game_config", { productId }),
  saveGameConfig: (config: import("./types").GameCustomConfig) =>
    invoke<void>("save_game_config", { config }),
  getGameConfigs: () => invoke<import("./types").GameCustomConfig[]>("get_game_configs"),
  linkExistingGameInstall: (productId: string, path: string) =>
    invoke<void>("link_existing_game_install", { productId, path }),
  uninstallGame: (productId: string, gameType?: string) =>
    invoke<void>("uninstall_game", { productId, gameType }),
  openGameFolder: (productId: string) => invoke<void>("open_game_folder", { productId }),
  openPrefixFolder: (productId: string | null = null) =>
    invoke<void>("open_prefix_folder", { productId }),
  getDefaultGamePrefix: (productId: string) =>
    invoke<string>("get_default_game_prefix", { productId }),
  backupPrefixSavedata: (productId: string) =>
    invoke<string>("backup_prefix_savedata", { productId }),
  openSavedataBackupsFolder: (productId: string) =>
    invoke<void>("open_savedata_backups_folder", { productId }),
  verifyGameFiles: (productId: string, gameType: string) =>
    invoke<import("./types").VerifyResult>("verify_game_files", { productId, gameType }),
  /** `productId` scopes the tool to a per-game runner/prefix; null means the shared settings. */
  openWinetricksGui: (productId: string | null = null) =>
    invoke<void>("open_winetricks_gui", { productId }),
  runWinetricksVerb: (verb: string, productId: string | null = null) =>
    invoke<string>("run_winetricks_verb", { verb, productId }),
  installWebview2: (productId: string | null = null) =>
    invoke<string>("install_webview2", { productId }),
  resetWinePrefix: (productId: string | null = null) =>
    invoke<import("./types").PrefixReset>("reset_wine_prefix", { productId }),
  pauseDownload: (productId: string) => invoke<void>("pause_download", { productId }),
  /** 優先: move a queued install to the front of the single-slot queue. */
  promoteDownload: (productId: string) => invoke<void>("promote_download", { productId }),
  resumeDownload: (productId: string) => invoke<void>("resume_download", { productId }),
  cancelDownload: (productId: string) => invoke<void>("cancel_download", { productId }),
  /** Unfinished installs stay on disk until replay is reflected in the next queue save. */
  saveDownloadQueue: (tasks: SavedDownload[]) => invoke<void>("save_download_queue", { tasks }),
  loadDownloadQueue: () => invoke<SavedDownload[]>("load_download_queue"),
  downloadGame: (params: {
    productId: string;
    gameType: string;
    installPathOverride: string | null;
    createShortcut: boolean;
    addToMenu: boolean;
    launchAfter: boolean;
  }) => invoke<string | null>("download_game", params),
  launchGame: (params: {
    productId: string;
    gameType: string;
    customWrapperOverride: string | null;
  }) => invoke<number>("launch_game", params),
  scanRunners: () => invoke<RunnerInfo[]>("scan_runners"),
  /** Whether `umu-run` is installed *and* answers with a version. */
  getUmuStatus: () => invoke<import("./types").UmuStatus>("get_umu_status"),
  /** DXVK/VKD3D presence in the prefix; `protonManaged` means Proton provides both itself. */
  getD3dStatus: (productId: string | null = null) =>
    invoke<import("./types").D3dStatus>("get_d3d_status", { productId }),
  getDiagnostics: (productId: string | null = null) =>
    invoke<import("./types").DiagnosticsReport>("get_diagnostics", { productId }),
  openLogFolder: () => invoke<void>("open_log_folder"),
  readLogTail: (lines?: number) => invoke<string>("read_log_tail", { lines: lines ?? null }),
  clearLogs: () => invoke<void>("clear_logs"),
  loadUiState: () => invoke<Record<string, unknown>>("load_ui_state"),
  saveUiState: (uiState: Record<string, unknown>) => invoke<void>("save_ui_state", { uiState }),
  exportSettingsBundle: (title: string, acceptLabel: string) =>
    invoke<string | null>("export_settings_bundle", { title, acceptLabel }),
  importSettingsBundle: (title: string, acceptLabel: string) =>
    invoke<boolean>("import_settings_bundle", { title, acceptLabel }),
  getSettings: () => invoke<RunnerSettings>("get_settings"),
  /** Config files quarantined as corrupt, or written by a newer build. Drained once. */
  takeConfigWarnings: () => invoke<import("./types").ConfigWarning[]>("take_config_warnings"),
  loadUiCache: () => invoke<import("./types").UiCache>("load_ui_cache"),
  saveUiCache: (cache: import("./types").UiCache) => invoke<void>("save_ui_cache", { cache }),
  clearUiCache: () => invoke<void>("clear_ui_cache"),
  openConfigFolder: () => invoke<void>("open_config_folder"),
  openDataFolder: () => invoke<void>("open_data_folder"),
  /** Read from the OS, so an entry removed outside the app shows up as disabled. */
  getAutostartState: () => invoke<boolean>("get_autostart_state"),
  openExternalUrl: (url: string) => invoke<void>("open_browser_url", { url }),
  openLoginWindow: (url: string) => invoke<void>("open_login_window", { url }),
  openBrowserGameWindow: (url: string, title?: string, productId?: string) =>
    invoke<void>("open_browser_game_window", { url, title, productId }),
  setTrayMenu: (labels: TrayMenuLabels) => invoke<void>("set_tray_menu", { labels }),
  setPortalLabels: (labels: PortalLabels) => invoke<void>("set_portal_labels", { labels }),
  listProtonSources: () => invoke<import("./types").ProtonSourceInfo[]>("list_proton_sources"),
  listProtonReleases: (
    source: import("./types").ProtonSourceId,
    channel?: import("./types").ProtonReleaseChannel
  ) => invoke<import("./types").ProtonRelease[]>("list_proton_releases", { source, channel }),
  installProtonRelease: (release: import("./types").ProtonRelease) =>
    invoke<string>("install_proton_release", { release }),
  cancelProtonInstall: () => invoke<void>("cancel_proton_install"),
  removeProtonRelease: (source: import("./types").ProtonSourceId, version: string) =>
    invoke<void>("remove_proton_release", { source, version }),
  listSavedataBackups: (productId: string) =>
    invoke<import("./types").SavedataBackupInfo[]>("list_savedata_backups", { productId }),
  restorePrefixSavedata: (productId: string, filename: string) =>
    invoke<void>("restore_prefix_savedata", { productId, filename }),
  pickPrefixFile: () => invoke<string | null>("pick_prefix_file"),
  runFileInPrefix: (productId: string, filePath: string) =>
    invoke<number>("run_file_in_prefix", { productId, filePath }),
  stopGame: (productId: string) => invoke<number>("stop_game", { productId }),
  exportSteamShortcut: (productId: string, title: string, coverUrl?: string | null) =>
    invoke<string[]>("export_steam_shortcut", { productId, title, coverUrl: coverUrl ?? null }),
};
