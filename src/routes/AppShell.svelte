<script lang="ts">
  import { locale, locales, setLocale, t, type Locale } from "#lib/i18n.svelte";
  import { onMount, onDestroy, tick } from "svelte";
  import { fade } from "svelte/transition";
  import { api, formatApiError, isAuthExpired } from "#lib/api.js";
  import { formatDmmComment } from "#lib/html.js";
  import { isTauri } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { APP_DISPLAY_NAME, buildWindowTitle } from "#lib/window-title.js";
  import DetailModal from "#lib/components/DetailModal.svelte";
  import HeaderBar from "#lib/components/HeaderBar.svelte";
  import DownloadDock from "#lib/components/DownloadDock.svelte";
  import GamePropertiesModal from "#lib/components/GamePropertiesModal.svelte";
  import LibraryView from "#lib/components/LibraryView.svelte";
  import SettingsModal from "#lib/components/SettingsModal.svelte";
  import StoreView from "#lib/components/StoreView.svelte";
  import ThemedSelect from "#lib/components/ThemedSelect.svelte";
  import Button from "#lib/components/Button.svelte";
  import MyPageView from "#lib/components/MyPageView.svelte";
  import AppDialogModal from "#lib/components/AppDialogModal.svelte";
  import AboutModal from "#lib/components/AboutModal.svelte";
  import AppContextMenu, {
    type ContextMenuItem,
    type ContextMenuState,
  } from "#lib/components/AppContextMenu.svelte";
  import LaunchStatusToast from "#lib/components/LaunchStatusToast.svelte";
  import FanzaWarningModal from "#lib/components/FanzaWarningModal.svelte";
  import LaunchNoticeModal from "#lib/components/LaunchNoticeModal.svelte";
  import NotificationModal from "#lib/components/NotificationModal.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import CouponView from "#lib/components/CouponView.svelte";
  import CatalogView from "#lib/components/CatalogView.svelte";
  import SubscriptionView from "#lib/components/SubscriptionView.svelte";
  import OnboardingWizard from "#lib/components/OnboardingWizard.svelte";
  import LoginModal from "#lib/components/LoginModal.svelte";
  import ActivationModal from "#lib/components/ActivationModal.svelte";
  import DownloadModal from "#lib/components/DownloadModal.svelte";
  import DocumentAgreementModal from "#lib/components/DocumentAgreementModal.svelte";
  import MaintenanceOverlay from "#lib/components/MaintenanceOverlay.svelte";
  import MissionModal from "#lib/components/MissionModal.svelte";
  import MissionDetailModal from "#lib/components/MissionDetailModal.svelte";
  import MissionPage from "#lib/components/MissionPage.svelte";
  import PrefixTools from "#lib/components/PrefixTools.svelte";
  import EnvPresets from "#lib/components/EnvPresets.svelte";
  import { accessLabel, actionLabel, gameAccess, playedLabel, rankGaugePercent } from "#lib/gameMeta.js";
  import { sanitizeHtml } from "#lib/html.js";
  import {
    createDmmLinkRouter,
    gamesNewsUrl,
    storeHost,
    subscriptionUrl,
  } from "#lib/dmm-link-router.js";
  import {
    countDownloadGames,
    filterLibraryGames,
    type LibraryFloor,
    type LibraryFormat,
    type LibraryInstallState,
    type LibrarySort,
  } from "#lib/library.js";
  import { modalLayer, modalZ, topModalId } from "#lib/modal-stack.svelte";
  import { homeToGameItem } from "#lib/types.js";
  import type {
    BrowserGame,
    D3dStatus,
    DiagnosticsReport,
    DocumentAgreementPrompt,
    DownloadProgress,
    FacetOption,
    GameAgreement,
    GameCustomConfig,
    GameItem,
    GenericBanner,
    HardwareInfo,
    HardwareList,
    ProductActions,
    SavedDownload,
    HomeGameItem,
    MissionCatalogData,
    MissionClaimReward,
    MissionDetail,
    MissionHeadline,
    MissionItem,
    MissionTermItem,
    ActivationConfirm,
    GameShortcutState,
    MissionProgressions,
    NotificationItem,
    NotificationConfig,
    ParsedDmmUri,
    RecentlyCheckedGame,
    RotationBanner,
    RunnerInfo,
    RunnerSettings,
    StartupInfo,
    StoreFloor,
    StoreTopBanners,
    UiCache,
    UmuStatus,
    UpdateInfo,
    UserRankInfo,
    UserSession,
    VerifyResult,
  } from "#lib/types.js";

  // Navigation State
  let activeTab = $state<"store" | "mygames" | "gamelist" | "subscription" | "mission" | "mypage">("store");
  let isAdultMode = $state<boolean>(false);
  let windowTitle = $derived.by(() => {
    const currentPage = {
      store: t("store"),
      mygames: t("my_games"),
      gamelist: t("catalog"),
      subscription: t("subscription"),
      mission: t("missions"),
      mypage: t("my_page"),
    }[activeTab];
    return buildWindowTitle(currentPage, isAdultMode ? "FANZA GAMES" : "DMM GAMES");
  });
  let searchQuery = $state<string>("");

  $effect(() => {
    document.title = windowTitle;
    if (isTauri()) {
      void getCurrentWindow()
        .setTitle(windowTitle)
        .catch((error: unknown) => console.error("Could not update the application window title.", error));
    }
  });

  // Version & Updates
  /**
   * DMM's protocol version (`version.json`, the `Client-version` header) — not this app's own
   * version. The API answers 912 when it lags, so it follows the published feed automatically.
   */
  let dmmClientVersion = $state<string>("5.5.28");
  let versionSuccessMsg = $state<string>("");

  // Caches for instant switching between DMM and FANZA
  const storeBannersCache = new Map<boolean, StoreTopBanners>();
  const newReleasesCache = new Map<boolean, HomeGameItem[]>();
  const paidRankingCache = new Map<boolean, HomeGameItem[]>();
  const freePopularCache = new Map<boolean, HomeGameItem[]>();
  const freeStartCache = new Map<boolean, HomeGameItem[]>();
  /** One cache entry per mode: the 遊び放題 page is four separate shelves. */
  type SubscriptionData = {
    banners: RotationBanner[];
    picks: HomeGameItem[];
    recent: HomeGameItem[];
    ranking: HomeGameItem[];
  };
  type PremiumShelfData = {
    recent: HomeGameItem[];
    ranking: HomeGameItem[];
    recentFailed: boolean;
    rankingFailed: boolean;
  };
  const subscriptionCache = new Map<boolean, SubscriptionData>();
  const premiumShelfRequests = new Map<boolean, Promise<PremiumShelfData>>();
  const missionCache = new Map<boolean, MissionCatalogData>();

  // User State
  let userSession = $state<UserSession>({
    access_token: null,
    user_id: null,
    nickname: null,
    email: null,
    games_id: null,
    avatar_image_url: null,
    point: null,
    chip: null,
  });

  // Games & Content
  let games = $state<GameItem[]>([]);
  let installedSet = $state<Set<string>>(new Set());
  let storeBanners = $state<StoreTopBanners>({ movie_banners: [], image_banners: [] });
  let activeHeroIndex = $state<number>(0);
  /** Hero promo media: a neutral loading backdrop until the first frame/image is ready. */
  let heroMediaReady = $state<boolean>(false);
  let heroVideoEl = $state<HTMLVideoElement | null>(null);
  /** Hero video audio, persisted so the choice survives slide changes and restarts. */
  let heroVolume = $state<number>(0.5);
  let heroMuted = $state<boolean>(true);
  let paidRanking = $state<HomeGameItem[]>([]);
  /** 基本無料おすすめ / ゲームプレイ開始ランキング — the two 無料ランキング shelves. */
  let freePopularRanking = $state<HomeGameItem[]>([]);
  let freeStartRanking = $state<HomeGameItem[]>([]);
  let newReleases = $state<HomeGameItem[]>([]);
  let newReleaseStart = $state(0);
  /** 事前登録受付中ゲーム — 「リリース直前」/「NEW」banners from /v5/view/r2/prerelease. */
  let prerelease = $state<HomeGameItem[]>([]);
  let preRegistrationBusyId = $state<string | null>(null);
  let newItems = $state<HomeGameItem[]>([]);
  let recommendGames = $state<HomeGameItem[]>([]);
  let myGameRecommendations = $state<HomeGameItem[]>([]);
  const myGameRecommendationsLoaded = new Set<boolean>();
  const myGameRecommendationRequests = new Map<boolean, Promise<void>>();
  let genericBanners = $state<GenericBanner[]>([]);
  /** Set when shelves were filled from cache because a request failed. */
  let staleNotice = $state<{ label: string; at: number } | null>(null);
  let newItemsFloor = $state<"free" | "paid">("paid");

  const RECENTLY_CHECKED_STORAGE_KEY = "dmmgp-native-recently-checked";
  let recentlyCheckedByScope = $state<Record<string, RecentlyCheckedGame[]>>({});
  let recentGames = $derived(recentlyCheckedByScope[recentlyCheckedScope(isAdultMode)] ?? []);
  let subscriptionBanners = $state<RotationBanner[]>([]);
  let subscriptionPicks = $state<HomeGameItem[]>([]);
  let subscriptionRecent = $state<HomeGameItem[]>([]);
  let subscriptionRanking = $state<HomeGameItem[]>([]);
  let subscriptionLoading = $state<boolean>(false);
  let subscriptionError = $state<string | null>(null);
  let missionData = $state<MissionCatalogData | null>(null);
  let missionTerms = $state<MissionTermItem[] | null>(null);
  let missionTermsError = $state<string | null>(null);
  let maintenanceVisible = $state(false);
  /** Mission details use `/v5/mission/mission`; catalog detail is reserved for step-up groups. */
  let missionDetail = $state<MissionDetail | null>(null);
  let missionDetailLoading = $state<boolean>(false);
  let missionDetailError = $state<string | null>(null);
  let missionDetailPanel = $state<MissionDetail | null>(null);
  let missionDetailPanelOpen = $state(false);
  let missionDetailPanelLoading = $state(false);
  let missionDetailPanelError = $state<string | null>(null);
  let missionDetailRequestSeq = 0;
  let missionDetailPanelRequestSeq = 0;
  let missionClaiming = $state<boolean>(false);
  let missionChallenging = $state<boolean>(false);
  let missionClaimAll = $state<boolean>(false);
  let userRank = $state<UserRankInfo | null>(null);
  let missionHeadline = $state<MissionHeadline | null>(null);
  let missionFilter = $state<"all" | "limited" | "daily" | "weekly" | "monthly">("all");
  let missionTermsRequestSeq = 0;

  $effect(() => {
    if (typeof window === "undefined") return;
    const showMaintenance = () => (maintenanceVisible = true);
    window.addEventListener("dmm-service-maintenance", showMaintenance);
    return () => window.removeEventListener("dmm-service-maintenance", showMaintenance);
  });

  // Store catalogue (ゲーム一覧) — GET /v5/view/search.
  // `genre` / `maker` / `q`, `sort` and `os` are all real API parameters; the API totals
  // reflect every server-side filter. Only `playType` (ダウンロード / ブラウザ) has no API
  // parameter and is applied locally over the loaded page.
  /** Keep in sync with `PAGE_SIZE` in lib.rs (30 — 6 rows × 5 columns, matching the official client). */
  const CATALOG_PAGE_SIZE = 30;
  let catalogFloor = $state<StoreFloor>("free");
  let catalogSort = $state<number>(0);
  let catalogKeyword = $state<string>("");
  let catalogPage = $state<number>(1);
  let catalogTotal = $state<number>(0);
  let catalogPageTitle = $state<string | null>(null);
  // 遊び放題 shelves also appear on the store top in the official client.
  let premiumRanking = $state<HomeGameItem[]>([]);
  let premiumRecent = $state<HomeGameItem[]>([]);
  let catalogItems = $state<HomeGameItem[]>([]);
  let catalogLoading = $state<boolean>(false);
  let catalogMaker = $state<string>("");
  let catalogGenre = $state<string>("");
  let catalogOs = $state<"all" | "windows" | "mac">("all");
  let catalogPlayType = $state<"all" | "download" | "browser">("all");
  let catalogMakerFacets = $state<FacetOption[]>([]);
  let catalogGenreFacets = $state<FacetOption[]>([]);
  let catalogRequestSeq = 0;

  /** Set when the API answers 211: FANZA content is not available to this account. */
  let fanzaBlocked = $state<boolean>(false);
  let storeServicePreferenceSaving = $state<boolean>(false);

  let contextMenu = $state<ContextMenuState | null>(null);
  let contextMenuEl = $state<HTMLDivElement | null>(null);

  // Product detail overlay
  let showDetailGame = $state<HomeGameItem | null>(null);

  /** Live notification feed behind the 通知 page; the backend watcher pushes new entries
      through `notifications:new`. */
  let notificationItems = $state<NotificationItem[]>([]);
  // The badge on 通知 is always the unread share of that same feed, so the badge, the page's
  // counts and the rows cannot disagree on any path.
  let unreadNotifications = $derived(notificationItems.filter((n) => !n.is_read).length);
  let notificationLoading = $state<boolean>(false);
  let notificationError = $state<string | null>(null);
  let notificationConfig = $state<NotificationConfig | null>(null);
  let notificationConfigLoading = $state<boolean>(false);
  let notificationConfigError = $state<string | null>(null);
  let unlistenNotifications: (() => void) | null = null;

  /** Whether the launcher is on screen; the tray entry is 隠す/表示 depending on it. */
  let windowVisible = $state<boolean>(true);

  /**
   * The tray menu and the desktop portal's chrome (folder picker title, accept button,
   * suspend-inhibit reason) are native: rebuild their copy whenever the language changes.
   */
  $effect(() => {
    void api
      .setTrayMenu({
        show: windowVisible ? t("hide_window") : t("show_window"),
        mygames: t("my_games"),
        store: t("store"),
        settings: t("settings_2"),
        quit: t("quit"),
      })
      .catch(() => {
        /* browser-only preview has no tray */
      });
    void api
      .setPortalLabels({
        install_folder_title: t("choose_install_folder"),
        accept: t("select"),
        download_reason: t("downloading_a_game"),
      })
      .catch(() => {
        /* browser-only preview has no backend */
      });
  });

  function openDetail(item: HomeGameItem) {
    recordRecentlyCheckedGame(item);
    showDetailGame = item;
  }

  function recentlyCheckedScope(targetAdult: boolean) {
    return `${encodeURIComponent(userSession.user_id ?? "guest")}:${
      targetAdult ? "adult" : "general"
    }`;
  }

  function isRecentlyCheckedGame(value: unknown): value is RecentlyCheckedGame {
    if (!value || typeof value !== "object") return false;
    const item = value as Record<string, unknown>;
    return (
      typeof item.product_id === "string" &&
      typeof item.title === "string" &&
      (typeof item.image_url === "string" || item.image_url === null) &&
      typeof item.is_adult === "boolean"
    );
  }

  function loadRecentlyCheckedGames(targetAdult = isAdultMode) {
    if (typeof localStorage === "undefined") return;
    const scope = recentlyCheckedScope(targetAdult);
    try {
      const raw = localStorage.getItem(`${RECENTLY_CHECKED_STORAGE_KEY}:${scope}`);
      const stored: unknown = raw ? JSON.parse(raw) : [];
      if (!Array.isArray(stored)) throw new Error("Recently checked data is not a list");
      recentlyCheckedByScope[scope] = stored.filter(isRecentlyCheckedGame).slice(0, 7);
    } catch (error) {
      console.error("Could not load recently checked games:", error);
      setStatus(t("could_not_load_recent_games"), 8000);
      recentlyCheckedByScope[scope] = [];
    }
  }

  function recordRecentlyCheckedGame(item: HomeGameItem) {
    if (typeof localStorage === "undefined") return;
    const scope = recentlyCheckedScope(item.is_adult);
    const checked: RecentlyCheckedGame = {
      product_id: item.product_id,
      title: item.title,
      image_url: item.image_url,
      is_adult: item.is_adult,
    };
    const existing = recentlyCheckedByScope[scope] ?? [];
    const next = [
      checked,
      ...existing.filter((game) => game.product_id !== item.product_id),
    ].slice(0, 7);
    recentlyCheckedByScope[scope] = next;
    try {
      localStorage.setItem(`${RECENTLY_CHECKED_STORAGE_KEY}:${scope}`, JSON.stringify(next));
    } catch (error) {
      console.error("Could not save recently checked games:", error);
      setStatus(t("could_not_save_recent_games"), 8000);
    }
  }

  async function loadLibraryViewPreferences() {
    const accountId = userSession.user_id ?? "guest";
    libraryPreferencesLoaded = false;
    libraryFloor = "all";
    libraryFormat = "downloads";
    libraryInstallState = "all";
    filterUpdateOnly = false;
    filterFavoriteOnly = false;
    librarySort = "recent";
    try {
      const preferences = await api.getLibraryViewPreferences(accountId);
      if (accountId !== (userSession.user_id ?? "guest")) return;
      libraryFloor = preferences.floor;
      libraryFormat = preferences.format;
      libraryInstallState = preferences.install_state;
      filterUpdateOnly = preferences.update_only;
      filterFavoriteOnly = preferences.favorite_only;
      librarySort = preferences.sort;
      libraryPreferencesSaveFailed = false;
      libraryPreferencesLoaded = true;
    } catch (error) {
      console.error("Could not load library view preferences:", error);
      if (accountId === (userSession.user_id ?? "guest")) {
        setStatus(t("could_not_load_library_preferences", { error: formatApiError(error) }), 8000);
      }
    }
  }

  $effect(() => {
    if (!libraryPreferencesLoaded) return;
    const accountId = userSession.user_id ?? "guest";
    const preferences = {
      floor: libraryFloor,
      format: libraryFormat,
      install_state: libraryInstallState,
      update_only: filterUpdateOnly,
      favorite_only: filterFavoriteOnly,
      sort: librarySort,
    };
    if (libraryPreferencesSaveTimer) clearTimeout(libraryPreferencesSaveTimer);
    libraryPreferencesSaveTimer = setTimeout(() => {
      libraryPreferencesSaveTimer = null;
      libraryPreferencesWriteQueue = libraryPreferencesWriteQueue.then(async () => {
        try {
          await api.saveLibraryViewPreferences(accountId, preferences);
          libraryPreferencesSaveFailed = false;
        } catch (error) {
          console.error("Could not save library view preferences:", error);
          if (!libraryPreferencesSaveFailed) {
            setStatus(t("could_not_save_library_preferences"), 8000);
            libraryPreferencesSaveFailed = true;
          }
        }
      });
    }, 350);
  });

  async function preRegisterGame(item: HomeGameItem): Promise<void> {
    if (preRegistrationBusyId) return;
    if (!userSession.access_token) {
      await openLoginDialog();
      return;
    }
    preRegistrationBusyId = item.product_id;
    try {
      await api.preRegisterGame(item.product_id, item.is_adult);
      setStatus(t("pre_registration_complete"), 6000);
      await loadGames();
    } catch (error) {
      setStatus(
        t("could_not_pre_register_game", { error: formatApiError(error) }),
        9000,
      );
    } finally {
      preRegistrationBusyId = null;
    }
  }

  function detailUpdateVersion(item: HomeGameItem | null): string | null {
    if (!item) return null;
    return updateInfos.find((u) => u.product_id === item.product_id)?.latest_version ?? null;
  }

  // Browser (non-install) games — /v5/mybrowsergames
  let browserGames = $state<BrowserGame[]>([]);
  // Per-period mission counters — /v5/mission/progressions
  let missionProgressions = $state<MissionProgressions | null>(null);
  let missionProgressionRequestSeq = 0;

  // Latest versions per owned game — /v5/mygame/updateinfos
  let updateInfos = $state<UpdateInfo[]>([]);
  let bulkUpdateRunning = $state(false);
  let bulkUpdateDone = $state(0);
  let bulkUpdateTotal = $state(0);
  let updateSet = $derived(new Set(updateInfos.map((u) => u.product_id)));

  let catalogPageCount = $derived(Math.max(1, Math.ceil(catalogTotal / CATALOG_PAGE_SIZE)));

  /** `os` is a server-side filter (`win` / `mac`); empty means every OS. */
  function catalogOsParam(): string {
    return catalogOs === "windows" ? "win" : catalogOs === "mac" ? "mac" : "";
  }

  /**
   * Paid-floor responses can contain zero-priced items, so hide them alongside the local
   * play-type filter. Supported OS stays server-side to keep paging and totals consistent.
   */
  function filterCatalogItems(list: HomeGameItem[]): HomeGameItem[] {
    const paidItems =
      catalogFloor === "paid" ? list.filter((item) => item.price != null && item.price > 0) : list;
    if (catalogPlayType === "all") return paidItems;
    return paidItems.filter((item) =>
      catalogPlayType === "download"
        ? (item.platform_name || "ダウンロード") === "ダウンロード"
        : item.platform_name === "ブラウザ"
    );
  }

  let catalogVisible = $derived(filterCatalogItems(catalogItems));

  /** One loaded catalogue page, cached so paging back and forth is instant. */
  type CatalogPage = {
    items: HomeGameItem[];
    total: number;
    pageTitle: string | null;
    makerFacets: FacetOption[];
    genreFacets: FacetOption[];
    page: number;
  };
  const catalogCache = new Map<string, CatalogPage>();
  const catalogPrefetching = new Set<string>();

  function catalogCacheKey(page: number): string {
    return [
      catalogFloor,
      catalogSort,
      catalogKeyword.trim(),
      catalogGenre,
      catalogMaker,
      catalogOsParam(),
      isAdultMode ? "adult" : "general",
      page,
    ].join("|");
  }

  function applyCatalogPage(data: CatalogPage) {
    catalogItems = data.items;
    catalogTotal = data.total;
    catalogPageTitle = data.pageTitle;
    catalogMakerFacets = data.makerFacets;
    catalogGenreFacets = data.genreFacets;
    catalogPage = data.page;
  }

  /**
   * Tab switch that also fills a surface whose first load failed or never ran,
   * so a stale login never leaves ゲーム一覧 / 遊び放題 blank.
   */
  function selectTab(
    tab: "store" | "mygames" | "gamelist" | "subscription" | "mission" | "mypage"
  ) {
    activeTab = tab;
    if (tab === "gamelist" && catalogItems.length === 0 && !catalogLoading) {
      void searchCatalog(1);
    }
    if (tab === "mygames" && !myGameRecommendationsLoaded.has(isAdultMode)) {
      void loadMyGameRecommendations(isAdultMode);
    }
    if (tab === "subscription" && subscriptionPicks.length === 0 && !subscriptionLoading) {
      void loadSubscriptionContent();
    }
    if (tab === "mission" && !missionData) {
      void loadMissionContent();
    }
  }

  /** Primary card action: same rules the badge shows (browser / 遊び放題 / 有料 / 無料). */
  function handleStoreAction(item: HomeGameItem) {
    switch (gameAccess(item)) {
      case "browser": {
        const ownedBrowser = browserGames.find(
          (bg) => bg.product_id.toLowerCase() === item.product_id.toLowerCase()
        );
        if (ownedBrowser) {
          void launchBrowserLibraryGame(ownedBrowser);
          return;
        }
        const url = item.link_url && /^https?:\/\//i.test(item.link_url) ? item.link_url : null;
        if (url) void openBrowserGameWindow(url, item.title, item.product_id);
        else openDetail(item);
        return;
      }
      case "paid":
        void openExternalPurchase(item);
        return;
      default: {
        const installed = installedSet.has(item.product_id);
        const owned = games.find((g) => g.product_id === item.product_id);
        if (installed && owned) void triggerLaunch(owned);
        else if (item.price != null && item.price > 0) void openExternalPurchase(item);
        else void openDownloadModalForGame(homeToGameItem(item));
      }
    }
  }

  function buildProductSearchFallbackUrl(title: string | undefined, isAdult: boolean): string {
    const host = isAdult ? "https://www.dmm.co.jp" : "https://www.dmm.com";
    const cleaned = title?.trim().replace(/\//g, " ");
    return cleaned
      ? `${host}/search/=/searchstr=${encodeURIComponent(cleaned)}/n1=FgRCW19Z/`
      : `${storeHost(isAdult)}/`;
  }

  function showPurchaseDisabledModal(options: {
    isAdult?: boolean;
    title?: string;
    productId?: string;
  } = {}) {
    const isAdult = options.isAdult ?? isAdultMode;
    const productId = options.productId;
    const fallbackUrl = productId
      ? buildProductSearchFallbackUrl(options.title, isAdult)
      : null;
    const urlPromise = productId
      ? api
          .resolveProductWebUrl(productId, options.title ?? null, isAdult)
          .then((resolved) => resolved ?? fallbackUrl!)
          .catch(() => fallbackUrl!)
      : null;
    purchaseModalContext = {
      title: options.title,
      url: fallbackUrl,
      urlPromise,
      isAdult,
    };
    if (urlPromise) {
      void urlPromise.then((resolved) => {
        if (purchaseModalContext?.urlPromise === urlPromise) {
          purchaseModalContext = { ...purchaseModalContext, url: resolved };
        }
      });
    }
  }

  /** Purchases stay outside the app; only the fixed official product page is offered. */
  function openExternalPurchase(item: HomeGameItem) {
    showPurchaseDisabledModal({
      isAdult: item.is_adult,
      title: item.title,
      productId: item.product_id,
    });
  }

  /** 211 is the API's "adult content not permitted"; surface it once instead of empty shelves. */
  function noteApiFailure(error: unknown, targetAdult = isAdultMode) {
    if (targetAdult && formatApiError(error).includes("211")) fanzaBlocked = true;
  }

  // Runners & Settings
  let runners = $state<RunnerInfo[]>([]);
  let umuStatus = $state<UmuStatus | null>(null);
  let d3dStatus = $state<D3dStatus | null>(null);
  // Same answers, but for the game open in the properties dialog: its runner and prefix can differ
  // from the global settings, so the tools there must not read the shared ones.
  let gameD3dStatus = $state<D3dStatus | null>(null);
  let gamePrefixBusy = $state(false);
  let gamePrefixStatus = $state("");
  let diagnostics = $state<DiagnosticsReport | null>(null);
  let settings = $state<RunnerSettings>({
    selected_runner_path: "",
    default_wine_prefix: "",
    custom_wrapper: "",
    extra_env: {},
    use_umu: true,
    default_install_root: "",
    hide_window_after_launch: false,
    onboarding_complete: false,
    close_to_tray: true,
    start_hidden: false,
    autostart_enabled: false,
    default_page: "store",
    skip_fanza_warning: false,
    theme: "light",
  });
  let settingsLoaded = $state(false);

  $effect(() => {
    if (!settingsLoaded) return;
    const mode = settings.theme ?? "light";
    const root = document.documentElement;
    root.setAttribute("data-theme", mode);
    // Mirrored for app.html's pre-paint script: settings arrive asynchronously, and without
    // this the first frame paints the default light palette before the effect runs.
    try {
      localStorage.setItem("dmm-theme", mode);
    } catch {
      /* storage disabled in the webview: the app still themes, it just flashes once. */
    }
    const mq = window.matchMedia?.("(prefers-color-scheme: dark)");
    const applyScheme = () => {
      const dark = mode === "dark" || (mode === "system" && Boolean(mq?.matches));
      root.style.colorScheme = dark ? "dark" : "light";
    };
    applyScheme();
    mq?.addEventListener("change", applyScheme);
    return () => mq?.removeEventListener("change", applyScheme);
  });

  /** 起動時の表示 options, in the order the official launcher lists them. */
  const startupPages: { value: RunnerSettings["default_page"]; label: string }[] = [
    { value: "store", label: "store" },
    { value: "mygames", label: "my_games" },
    { value: "gamelist", label: "catalog" },
    { value: "subscription", label: "subscription" },
  ];

  // Library Filters
  /** Floor is chosen here, not inherited from the store toggle: owned R18 titles must stay
      reachable while browsing DMM, and vice versa. */
  let libraryFloor = $state<LibraryFloor>("all");
  let libraryFormat = $state<LibraryFormat>("downloads");
  let libraryInstallState = $state<LibraryInstallState>("all");
  let filterUpdateOnly = $state<boolean>(false);
  let filterFavoriteOnly = $state<boolean>(false);
  let librarySort = $state<LibrarySort>("recent");
  let libraryPreferencesLoaded = $state(false);
  let libraryPreferencesSaveTimer: ReturnType<typeof setTimeout> | null = null;
  let libraryPreferencesWriteQueue: Promise<void> = Promise.resolve();
  let libraryPreferencesSaveFailed = false;
  let gameVerifyBusy = $state<boolean>(false);
  let gameVerifyResult = $state<VerifyResult | null>(null);
  let gameVerifyError = $state<string>("");

  // In-App Modals & Overlays (No unwanted external browser ejections!)
  let showUserDropdown = $state<boolean>(false);
  /** The avatar chip the account menu hangs from, and the anchor measured under it. */
  let userMenuWrapEl = $state<HTMLElement | null>(null);
  let userMenuAnchor = $state<{ top: number; right: number }>({ top: 54, right: 12 });
  type AppDialogRequest = {
    kind: "alert" | "confirm";
    message: string;
    resolve: (accepted: boolean) => void;
  };
  let appDialogRequest = $state<AppDialogRequest | null>(null);
  let showAboutModal = $state(false);
  const appDialogQueue: AppDialogRequest[] = [];
  let appDialogElement = $state<HTMLElement | null>(null);
  let appDialogReturnFocus: HTMLElement | null = null;

  function showAppDialog(kind: AppDialogRequest["kind"], message: string): Promise<boolean> {
    return new Promise((resolve) => {
      const request = { kind, message, resolve };
      if (appDialogRequest) {
        appDialogQueue.push(request);
        return;
      }

      const focused = document.activeElement;
      appDialogReturnFocus = focused instanceof HTMLElement ? focused : null;
      appDialogRequest = request;
      void focusAppDialog();
    });
  }

  function showAppAlert(message: string): Promise<void> {
    return showAppDialog("alert", message).then(() => undefined);
  }

  function showAppConfirm(message: string): Promise<boolean> {
    return showAppDialog("confirm", message);
  }

  async function focusAppDialog() {
    await tick();
    appDialogElement?.querySelector<HTMLButtonElement>("button:not([disabled])")?.focus();
  }

  function closeAppDialog(accepted: boolean) {
    const current = appDialogRequest;
    if (!current) return;

    const next = appDialogQueue.shift() ?? null;
    appDialogRequest = next;
    current.resolve(accepted);

    if (next) {
      void focusAppDialog();
      return;
    }

    const returnFocus = appDialogReturnFocus;
    appDialogReturnFocus = null;
    void tick().then(() => returnFocus?.focus());
  }

  /** A dialog owns the screen: a menu left open behind the backdrop must not float over it. */
  $effect(() => {
    if (topModalId()) showUserDropdown = false;
  });
  let showLoginModal = $state<boolean>(false);
  let showSettingsModal = $state<boolean>(false);
  /** First-launch setup, shown until `onboarding_complete` is stored. */
  let showOnboarding = $state<boolean>(false);
  /** 表示サービス = FANZA GAMES asks for confirmation first, like the official client. */
  let fanzaWarningOpen = $state<boolean>(false);
  let fanzaDontAskAgain = $state<boolean>(false);
  let fanzaWarningPurpose: "current" | "startup" = "current";
  /** Bumped when the FANZA confirmation is dismissed, to re-render the settings radio. */
  let serviceRadioVersion = $state<number>(0);
  /** Settings dialog follows the official 設定 tab order: アプリ / デバイス / ゲーム. */
  let settingsTab = $state<"app" | "device" | "game">("app");
  let hardware = $state<HardwareList | null>(null);
  let hardwareError = $state<string | null>(null);
  let refreshingDevices = $state<boolean>(false);
  let deviceAuthBusy = $state<boolean>(false);
  let deviceAuthError = $state<string | null>(null);
  let deviceAuthCode = $state("");
  let deviceName = $state("");
  let showDownloadModal = $state<boolean>(false);
  let showMissionModal = $state<boolean>(false);
  /** Startup お知らせ: the official client's LAUNCH_POPUP generic banner, once per launch. */
  let launchNotice = $state<GenericBanner | null>(null);
  /** 「このお知らせを次回から表示しない」 ticked in the open お知らせ. */
  let showCouponModal = $state<boolean>(false);
  /** 通知 is a dialog over whatever page is open, like the official client's notification panel. */
  let showNotificationsModal = $state<boolean>(false);
  let purchaseModalContext = $state<{
    title?: string;
    url?: string | null;
    urlPromise?: Promise<string> | null;
    isAdult?: boolean;
  } | null>(null);
  /** Per-game configs, used to tell a self-downloaded install from a linked external folder. */
  let gameConfigMap = $state<Record<string, GameCustomConfig>>({});

  // Download Target State
  let downloadTargetGame = $state<GameItem | null>(null);
  let downloadInstallPath = $state<string>("");
  let downloadLaunchAfter = $state<boolean>(true);
  let downloadCreateShortcut = $state<boolean>(true);
  let downloadAddToMenu = $state<boolean>(true);
  // アクティベーションコード: validate first, register only after the products are shown.
  let showActivationModal = $state<boolean>(false);
  let activationCode = $state<string>("");
  let activationConfirm = $state<ActivationConfirm | null>(null);
  let activationBusy = $state<boolean>(false);
  let activationError = $state<string | null>(null);
  let activationDone = $state<boolean>(false);
  /** Shortcut files that already exist for the game open in the settings flyout. */
  let gameShortcutState = $state<GameShortcutState | null>(null);
  let shortcutBusy = $state<boolean>(false);
  /** An unowned title is claimed into マイゲーム as part of its first install. */
  let downloadNeedsClaim = $derived(
    !!downloadTargetGame && !games.some((g) => g.product_id === downloadTargetGame?.product_id)
  );
  /** The title's EULA (`/v5/agreement`); install info answers rc 308 until it is confirmed. */
  let downloadAgreements = $state<GameAgreement[]>([]);
  let downloadAgreementAccepted = $state<boolean>(false);
  let downloadAgreementsOpen = $state<boolean>(false);
  /** Until the EULA request settles, ダウンロードする must stay disabled — an early click
      would otherwise start a download that the 308 gate then refuses. */
  let downloadAgreementsLoading = $state<boolean>(false);
  let downloadAgreementsError = $state<string | null>(null);

  // Per-game runner & launch options override
  let selectedGame = $state<GameItem | null>(null);
  let gameWrapperOverride = $state<string>("");
  let showGamePropertiesModal = $state<boolean>(false);
  let editingGame = $state<GameItem | null>(null);
  let editingGameConfig = $state<GameCustomConfig | null>(null);

  /** The download dock only stays fully open on マイゲーム; elsewhere it folds to one row. */
  $effect(() => {
    downloadDockExpanded = activeTab === "mygames";
  });

  /**
   * Unfinished installs survive a quit: every change to the queued/running set is written to
   * `$XDG_STATE_HOME/dmmgp-native/download-queue.json`, and the next launch replays it (see `onMount`).
   * The signature guard keeps a progress tick from rewriting the file every 150 ms.
   */
  let savedQueueSignature = "";
  let downloadQueueWriteQueue: Promise<void> = Promise.resolve();
  /** Flips once startup has read the saved queue, so nothing overwrites it before replay. */
  let downloadQueueReady = $state<boolean>(false);
  let downloadQueueEventsReady = false;
  let downloadQueueRestoreInProgress = false;
  $effect(() => {
    if (!downloadQueueReady) return;
    const entries: SavedDownload[] = [];
    for (const task of downloadTasks) {
      if (task.failed || task.completed) continue;
      const options = downloadTaskOptions[task.product_id];
      if (!options) continue;
      entries.push({
        product_id: task.product_id,
        title: task.title,
        game_type: options.gameType,
        install_path_override: options.installPathOverride,
        create_shortcut: options.createShortcut,
        add_to_menu: options.addToMenu,
        launch_after: options.launchAfter,
      });
    }
    const signature = JSON.stringify(entries);
    if (signature === savedQueueSignature) return;
    savedQueueSignature = signature;
    downloadQueueWriteQueue = downloadQueueWriteQueue.then(async () => {
      try {
        await api.saveDownloadQueue(entries);
      } catch (error) {
        savedQueueSignature = "";
        console.error("Could not save the download queue:", error);
        setStatus(t("could_not_save_download_queue"), 8000);
      }
    });
  });

  /** The element of the dialog currently in front, picked by the stack's z-index. */
  function frontDialogElement(): HTMLElement | null {
    const layers = Array.from(
      document.querySelectorAll<HTMLElement>(".dmm-modal-backdrop, .backdrop, .onboarding-backdrop")
    );
    let front: HTMLElement | null = null;
    for (const layer of layers) {
      const z = Number(getComputedStyle(layer).zIndex);
      if (!front || z >= Number(getComputedStyle(front).zIndex)) front = layer;
    }
    return front;
  }

  const FOCUSABLE_SELECTOR =
    "button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), a[href], [tabindex]:not([tabindex='-1'])";

  /**
   * A dialog owns the keyboard while it is open: focus moves into the front-most one and returns
   * to where it was on close. Tab is kept inside it in the window keydown handler below.
   */
  let lastFrontModal: string | null = null;
  let focusBeforeModal: HTMLElement | null = null;
  $effect(() => {
    const top = topModalId();
    if (top === lastFrontModal) return;
    lastFrontModal = top;
    if (top) {
      focusBeforeModal =
        document.activeElement instanceof HTMLElement ? document.activeElement : null;
      void (async () => {
        await tick();
        frontDialogElement()?.querySelector<HTMLElement>(FOCUSABLE_SELECTOR)?.focus();
      })();
      return;
    }
    focusBeforeModal?.focus?.();
    focusBeforeModal = null;
  });

  let loginUrl = $state<string>("");
  let authCodeInput = $state<string>("");
  let loginError = $state<string>("");
  let authenticating = $state<boolean>(false);
  let winetricksStatus = $state<string>("");
  /** Official destinations published by /v5/startup (point, chip, support). */
  let startupInfo = $state<StartupInfo | null>(null);
  let documentAgreementPrompt = $state<DocumentAgreementPrompt | null>(null);
  let documentAgreementCheckError = $state<string | null>(null);
  let documentAgreementSubmitError = $state<string | null>(null);
  let documentAgreementChecking = $state(false);
  let documentAgreementSubmitting = $state(false);
  let documentAgreementAccepted = $state(false);
  let documentAgreementCheckSequence = 0;

  async function checkDocumentAgreement(): Promise<void> {
    const sequence = ++documentAgreementCheckSequence;
    if (!userSession.access_token) {
      documentAgreementPrompt = null;
      documentAgreementCheckError = null;
      return;
    }

    documentAgreementChecking = true;
    documentAgreementCheckError = null;
    try {
      const prompt = await api.getDocumentAgreementPrompt();
      if (sequence !== documentAgreementCheckSequence) return;
      documentAgreementPrompt = prompt;
      documentAgreementAccepted = false;
      documentAgreementSubmitError = null;
    } catch (error) {
      if (sequence === documentAgreementCheckSequence) {
        documentAgreementCheckError = formatApiError(error);
      }
    } finally {
      if (sequence === documentAgreementCheckSequence) {
        documentAgreementChecking = false;
      }
    }
  }

  async function submitDocumentAgreement(): Promise<void> {
    if (!documentAgreementPrompt || !documentAgreementAccepted || documentAgreementSubmitting) return;
    documentAgreementSubmitting = true;
    documentAgreementSubmitError = null;
    try {
      userSession = await api.submitDocumentAgreement();
      documentAgreementPrompt = null;
      documentAgreementAccepted = false;
      void syncAccountStartupPage();
    } catch (error) {
      documentAgreementSubmitError = formatApiError(error);
    } finally {
      documentAgreementSubmitting = false;
    }
  }

  function missionUrl(path: "/medal/" | "/medal/history/"): string {
    const host = isAdultMode
      ? "https://mission.games.dmm.co.jp"
      : "https://mission.games.dmm.com";
    return `${host}${path}`;
  }

  function missionProfileRegistrationUrl(): string {
    const host = isAdultMode
      ? "https://personal.games.dmm.co.jp"
      : "https://personal.games.dmm.com";
    return `${host}/profile/regist/`;
  }

  function supportUrl(): string {
    // `/v5/startup` advertises app-gameplayer.dmm.com/help, which answers 403 to browsers;
    // the public help centre is the only usable destination.
    return "https://support.dmm.com/";
  }

  // Download State. The backend runs one install at a time, so the dock lists every task and
  // the ones still waiting stay visibly 待機中 instead of fighting over the progress bar.
  type DownloadTask = DownloadProgress & {
    queued?: boolean;
    /** The run ended with an error; the row stays until 再試行 or 閉じる. */
    failed?: boolean;
    /** The install finished; the row lingers with 起動 / フォルダを開く. */
    completed?: boolean;
    /** `/v5/launch` needs the same `game_type` the install used. */
    game_type?: string;
  };

  /** What 再試行 restarts: the exact options the install was originally started with. */
  type DownloadOptions = {
    gameType: string;
    installPathOverride: string | null;
    createShortcut: boolean;
    addToMenu: boolean;
    launchAfter: boolean;
  };

  let downloadTasks = $state<DownloadTask[]>([]);
  let downloadTaskOptions = $state<Record<string, DownloadOptions>>({});
  /** Cover art captured when a download starts; resumed queues fall back to the library row. */
  let downloadCovers = $state<Record<string, string>>({});
  /** Rows that ended (完了 / failed) leave on their own after a while, unless dismissed first. */
  const downloadRowTimers = new Map<string, ReturnType<typeof setTimeout>>();
  /** Full-size dock on マイゲーム; every other page shows the compact summary row. */
  let downloadDockExpanded = $state<boolean>(true);
  /** From the third task on, the waiting ones fold into a queue list under the active row. */
  let downloadQueueOpen = $state<boolean>(false);
  /** Measured dock height; the page reserves that much scroll space below its content. */
  let downloadDockHeight = $state<number>(0);
  let launchStatus = $state<string>("");
  let statusToastTimer: ReturnType<typeof setTimeout> | null = null;

  /** Shows the bottom-left status toast and hides it again after five seconds. */
  function setStatus(message: string, timeoutMs = 5000) {
    if (statusToastTimer) clearTimeout(statusToastTimer);
    launchStatus = message;
    statusToastTimer = null;
    if (!message || timeoutMs <= 0) return;
    statusToastTimer = setTimeout(() => {
      launchStatus = "";
      statusToastTimer = null;
    }, timeoutMs);
  }

  function dismissStatusToast() {
    if (statusToastTimer) clearTimeout(statusToastTimer);
    statusToastTimer = null;
    launchStatus = "";
  }

  // Per-floor totals for the segmented control, so the split is visible before filtering.
  let libraryCounts = $derived(countDownloadGames(games));

  // Derived filtered library games
  let filteredGames = $derived(
    filterLibraryGames({
      games,
      installedIds: installedSet,
      floor: libraryFloor,
      installState: libraryInstallState,
      search: searchQuery,
      updateIds: updateSet,
      updateOnly: filterUpdateOnly,
      favoriteOnly: filterFavoriteOnly,
      sort: librarySort,
      locale: locale(),
      gameConfigs: gameConfigMap,
    }),
  );
  let myGameRecommendationItems = $derived.by(() => {
    const ownedIds = new Set(
      [...games, ...browserGames].map((game) => game.product_id.toLowerCase()),
    );
    const seenIds = new Set<string>();
    const items: HomeGameItem[] = [];

    for (const candidate of [
      ...myGameRecommendations,
      ...freePopularRanking,
      ...newReleases,
    ]) {
      const productId = candidate.product_id.toLowerCase();
      if (
        !productId ||
        ownedIds.has(productId) ||
        seenIds.has(productId) ||
        gameAccess(candidate) === "paid"
      ) {
        continue;
      }

      seenIds.add(productId);
      items.push(candidate);
      if (items.length === 10) break;
    }

    return items;
  });

  onMount(async () => {
    // Shelf snapshots live in the XDG cache dir now; load them before the first request so a
    // failed shelf can fall back immediately. A missing/corrupt cache is simply empty.
    try {
      uiCache = await api.loadUiCache();
    } catch (error) {
      console.error("Could not load the UI cache:", error);
      uiCache = {};
    }
    // One-shot migration from the old `localStorage` cache, which is now unused.
    try {
      if (Object.keys(uiCache).length === 0) {
        const legacy: UiCache = {};
        for (let index = localStorage.length - 1; index >= 0; index--) {
          const key = localStorage.key(index);
          if (!key?.startsWith("dmm-cache:")) continue;
          try {
            const parsed = JSON.parse(localStorage.getItem(key) ?? "null");
            if (parsed && typeof parsed.at === "number") {
              legacy[key.slice("dmm-cache:".length)] = parsed;
            }
          } catch {
            /* drop the broken legacy entry */
          }
          localStorage.removeItem(key);
        }
        if (Object.keys(legacy).length > 0) {
          uiCache = legacy;
          scheduleUiCacheSave();
        }
      }
    } catch {
      /* storage unavailable */
    }
    // A quarantined or newer-schema config is reported once, with the path and backup name.
    try {
      const warnings = await api.takeConfigWarnings();
      if (warnings.length > 0) {
        setStatus(warnings.map((warning) => t(warning.key, warning.vars)).join(" "), 12000);
      }
    } catch {
      /* older backend without the command */
    }

    try {
      // Hero video audio is a user preference, not per-slide state.
      const savedAudio = JSON.parse(localStorage.getItem("dmm-hero-audio") ?? "null") as {
        volume?: number;
        muted?: boolean;
      } | null;
      if (savedAudio) {
        if (typeof savedAudio.volume === "number") {
          heroVolume = Math.min(1, Math.max(0, savedAudio.volume));
        }
        if (typeof savedAudio.muted === "boolean") heroMuted = savedAudio.muted;
      }
    } catch {
      /* no stored preference yet */
    }

    // Separate from the event bridge below: a missing window handle must not skip the listeners.
    try {
      windowVisible = await getCurrentWindow().isVisible();
    } catch {
      /* browser-only preview has no window handle */
    }

    try {
      await listen<{ product_id: string; playtime_seconds: number; last_played_at?: number | null }>(
        "game-exited",
        (event) => {
          const { product_id, playtime_seconds, last_played_at } = event.payload;
          const prev = gameConfigMap[product_id];
          if (prev) {
            gameConfigMap = {
              ...gameConfigMap,
              [product_id]: { ...prev, playtime_seconds, last_played_at },
            };
          } else {
            void refreshGameConfigs();
          }
        }
      );
      await listen<boolean>("window-visibility", (event) => {
        windowVisible = event.payload;
      });
      // Closing to the tray can be invisible on panels without an appindicator extension.
      let trayNoticeShown = false;
      await listen("window-hidden-to-tray", () => {
        if (trayNoticeShown) return;
        trayNoticeShown = true;
        void api
          .showDesktopNotification(
            "launcher-tray",
              APP_DISPLAY_NAME,
            t("the_launcher_stays_in_the")
          )
          .catch(() => {});
      });
    } catch {
      /* browser-only preview has no window handle */
    }

    try {
      const publishedVersionRequest = api.checkLauncherUpdate().catch(() => null);
      // These reads do not depend on one another, so avoid serial IPC and Steam filesystem scans.
      const [ver, loggedIn, scannedRunners, loadedSettings] = await Promise.all([
        api.getLauncherVersion(),
        api.checkLogin(),
        api.scanRunners(),
        api.getSettings(),
      ]);
      dmmClientVersion = ver;
      const publishedVersion = await publishedVersionRequest;
      // The DMM client version is plumbing, not a software update: an old string makes the API
      // answer 912, so adopt the published one right away and only report that it changed.
      if (publishedVersion && publishedVersion !== dmmClientVersion) {
        try {
          await api.applyLauncherUpdate(publishedVersion);
          dmmClientVersion = publishedVersion;
          versionSuccessMsg = t("dmm_client_version_updated_to_v", { version: publishedVersion });
          setTimeout(() => (versionSuccessMsg = ""), 6000);
        } catch (e) {
          console.error("Could not adopt the published DMM client version:", e);
        }
      }

      let startupInfoRequest: Promise<StartupInfo | null> = Promise.resolve(null);
      let accountStartupPageRequest: Promise<"mygames" | "store" | null> = Promise.resolve(null);
      let gamesLoadRequest: Promise<void> = Promise.resolve();
      if (loggedIn) {
        userSession = await api.getUserSession();
        void checkDocumentAgreement();
        accountStartupPageRequest = api.getAccountStartupPage().catch((error) => {
          console.error("Could not load the account startup page:", error);
          setStatus(
            t("could_not_sync_startup_page", { error: formatApiError(error) }),
            9000,
          );
          return null;
        });
        setAdultMode(userSession.is_store_start_to_adult ?? false, false);
        gamesLoadRequest = loadGames();
        startupInfoRequest = api.getStartupInfo().catch(() => null);
      }
      loadRecentlyCheckedGames();

      // 3. Load Runners & System Settings
      runners = scannedRunners;
      settings = loadedSettings;
      await loadLibraryViewPreferences();
      settingsLoaded = true;
      // Start the first visible shelf before waiting for runner probes and account preferences.
      void loadStoreContent();
      // The autostart entry lives in the OS, so trust it over the stored flag.
      const [loadedUmuStatus, loadedD3dStatus, autostartEnabled] = await Promise.all([
        api.getUmuStatus().catch(() => null),
        api.getD3dStatus().catch(() => null),
        api.getAutostartState().catch(() => settings.autostart_enabled),
      ]);
      umuStatus = loadedUmuStatus;
      d3dStatus = loadedD3dStatus;
      settings.autostart_enabled = autostartEnabled;
      const accountStartupPage = await accountStartupPageRequest;
      if (
        accountStartupPage &&
        (settings.default_page === "store" || settings.default_page === "mygames") &&
        settings.default_page !== accountStartupPage
      ) {
        settings.default_page = accountStartupPage;
        try {
          await api.saveSettings(settings);
        } catch (error) {
          console.error("Could not persist the account startup page locally:", error);
          setStatus(
            t("could_not_sync_startup_page", { error: formatApiError(error) }),
            9000,
          );
        }
      }
      if (!settings.onboarding_complete) showOnboarding = true;
      // 起動時の表示, applied on a cold start only; the wizard and deep links still win.
      if (settings.onboarding_complete) {
        const preferred = settings.default_page;
        if (["mygames", "store", "gamelist", "subscription"].includes(preferred)) {
          selectTab(preferred);
        }
      }
      // The first-run wizard takes precedence; otherwise open the startup お知らせ.
      if (settings.onboarding_complete) void loadLaunchNotice();

      // 4. Load every surface independently. Awaiting them in sequence made the
      // catalogue sit empty until the slowest shelf answered (or a manual reset).
      void loadSubscriptionContent();
      void loadMissionContent();
      void loadUpdateInfos();
      void loadNotifications();
      // New notifications arrive from the backend watcher (60 s poll of the
      // notification host): refresh the badge and merge them into the open feed.
      void listen<NotificationItem[]>("notifications:new", (event) => {
        const incoming = event.payload ?? [];
        if (incoming.length === 0) return;
        const ids = new Set(incoming.map((n) => n.id));
        notificationItems = [
          ...incoming,
          ...notificationItems.filter((n) => !ids.has(n.id)),
        ];
      }).then((unlisten) => {
        unlistenNotifications = unlisten;
      });
      void loadUserRank();
      void loadNewItems();
      void loadRecommendGames();
      void loadGenericBanners();
      void loadPrerelease();
      void loadBrowserGames();
      void loadMissionProgressions();
      void searchCatalog(1);
      startupInfo = await startupInfoRequest;

      // Pre-warm the alternate mode store cache in background for instant switching
      setTimeout(() => {
        void loadStoreContent(!isAdultMode);
      }, 1500);

      // Listen for download events from Rust backend
      await listen<DownloadProgress>("download-progress", (event) => {
        const progress = event.payload;
        const existing = downloadTasks.findIndex((task) => task.product_id === progress.product_id);
        const previous = existing >= 0 ? downloadTasks[existing] : null;
        // A fresh run for a game must cancel the lingering 完了 row's removal timer, or it would
        // delete the live row when it fires.
        if (!progress.is_finished) clearTaskRemovalTimer(progress.product_id);
        const failed = progress.status === "failed";
        const completed = progress.is_finished && !failed;
        const next: DownloadTask = {
          ...progress,
          // The run keeps the game type the download used, so 起動 and 再試行 work from the row.
          game_type: previous?.game_type ?? downloadTaskOptions[progress.product_id]?.gameType,
          failed,
          completed,
        };
        // A failed run reports no bytes; keep the bar where it stopped instead of resetting it.
        if (failed && previous) {
          next.downloaded_bytes = previous.downloaded_bytes;
          next.total_bytes = previous.total_bytes || progress.total_bytes;
          next.percentage = previous.percentage;
          next.total_files = previous.total_files;
          next.current_file_index = previous.current_file_index;
        }
        if (existing >= 0) downloadTasks[existing] = next;
        else downloadTasks.push(next);

        if (failed) {
          setStatus(t("download_failed_title", { title: progress.title }), 8000);
          return;
        }

        if (progress.is_finished) {
          const productId = progress.product_id;
          if (progress.status === "cancelled") {
            downloadTasks = downloadTasks.filter((task) => task.product_id !== productId);
            return;
          }
          installedSet.add(productId);
          scheduleTaskRemoval(productId);
        }
      });

      // A task that is waiting for the download slot: shown as 待機中 with a cancel button.
      await listen<{ product_id: string; title: string }>("download-queued", (event) => {
        const { product_id, title } = event.payload;
        if (downloadTasks.some((task) => task.product_id === product_id)) return;
        downloadTasks.push({
          product_id,
          title,
          current_file: "",
          current_file_index: 0,
          total_files: 0,
          downloaded_bytes: 0,
          total_bytes: 0,
          percentage: 0,
          speed_mbps: 0,
          is_paused: false,
          is_finished: false,
          error: null,
          status: "downloading",
          queued: true,
        });
      });
      downloadQueueEventsReady = true;

      // Installs the user had queued or running when the app last closed: resume them in their
      // original order while keeping the on-disk queue until the next state is saved.
      if (userSession.access_token) {
        await gamesLoadRequest;
        await restoreDownloadQueue();
      }

      // Listen for URI schemes from browser / external deep links
      await listen<ParsedDmmUri>("uri-scheme-opened", async (event) => {
        await handleUriScheme(event.payload);
      });

      // Tray navigation: Rust already showed the window, this only picks the view.
      await listen<string>("tray-action", (event) => {
        switch (event.payload) {
          case "mygames":
            selectTab("mygames");
            break;
          case "store":
            selectTab("store");
            break;
          case "settings":
            settingsTab = "app";
            showSettingsModal = true;
            break;
        }
      });

      // Shortcut / launch-after problems are reported separately from the download:
      // the files are on disk either way.
      void listen<string>("shortcut-error", (event) => {
        void showAppAlert(t("could_not_create_the_shortcut", { error: formatApiError(event.payload) }));
      });
      void listen<string>("launch-error", (event) => {
        void showAppAlert(t("could_not_launch_the_game", { error: formatApiError(event.payload) }));
      });

      // Check initial launch URI (if launched via browser link)
      const initialUri = await api.getInitialUri();
      if (initialUri) {
        await handleUriScheme(initialUri);
      }
    } catch (e) {
      console.error("Initialization error:", e);
    }
  });

  /**
   * Opens the live `/getLogNotification` feed as a dialog. It is wired to the same state the
   * 60 s watcher updates, so entries that arrive while it is open appear immediately, and the
   * bell's unread badge still describes the feed.
   */
  function openNotifications() {
    showUserDropdown = false;
    showNotificationsModal = true;
    // Re-read on every open: anything the watcher has not delivered yet still shows up.
    void loadNotifications();
  }

  async function loadNotifications() {
    // The feed needs the service_token from /v5/userinfo, so a signed-out launcher has no
    // notifications to show — that is an empty state, not a request failure to report.
    if (!userSession.access_token) {
      notificationItems = [];
      notificationError = null;
      notificationLoading = false;
      return;
    }
    // A refresh keeps the feed that is already on screen; only an empty one needs “loading”.
    notificationLoading = notificationItems.length === 0;
    notificationError = null;
    try {
      notificationItems = await api.getNotifications();
    } catch (e) {
      console.error("Error loading notifications:", e);
      // The last successful feed stays on screen, so a failed refresh reports itself without
      // rewriting the rows or the badge.
      notificationError = formatApiError(e);
    } finally {
      notificationLoading = false;
    }
  }

  async function loadNotificationConfig() {
    if (!userSession.access_token) {
      notificationConfig = null;
      notificationConfigError = null;
      return;
    }
    notificationConfigLoading = true;
    notificationConfigError = null;
    try {
      notificationConfig = await api.getNotificationConfig();
    } catch (e) {
      notificationConfigError = formatApiError(e);
    } finally {
      notificationConfigLoading = false;
    }
  }

  async function allowAllNotificationGenres() {
    notificationConfigLoading = true;
    notificationConfigError = null;
    try {
      await api.allowAllNotifications();
      await loadNotificationConfig();
      setStatus(t("notification_settings_updated"));
    } catch (e) {
      notificationConfigError = formatApiError(e);
    } finally {
      notificationConfigLoading = false;
    }
  }

  async function updateNotificationPreference(
    item: NotificationConfig["items"][number],
    allowed: number,
  ) {
    notificationConfigLoading = true;
    notificationConfigError = null;
    try {
      await api.updateNotificationConfig(item.genre, allowed);
      notificationConfig = await api.getNotificationConfig();
      setStatus(t("notification_settings_updated"));
    } catch (e) {
      notificationConfigError = formatApiError(e);
    } finally {
      notificationConfigLoading = false;
    }
  }

  /**
   * Mark one notification read on DMM, then mirror it locally.
   *
   * `/updateUserNotification` reports acceptance per id, so an entry only flips to read when the
   * service actually took it: a refused or failed call keeps it unread, which keeps the badge and
   * the 未読 count honest instead of claiming DMM agreed.
   */
  async function markNotificationRead(id: number) {
    try {
      const marked = await api.markNotificationsRead([id]);
      if (marked === 0) {
        setStatus(t("could_not_mark_as_read"));
        return;
      }
    } catch (e) {
      console.error("Failed to mark notification read:", e);
      setStatus(t("could_not_mark_as_read"));
      return;
    }
    notificationItems = notificationItems.map((n) =>
      n.id === id ? { ...n, is_read: true } : n
    );
  }

  async function markAllNotificationsRead(ids: number[]) {
    const unreadIds = ids.filter((id) =>
      notificationItems.some((item) => item.id === id && !item.is_read)
    );
    if (unreadIds.length === 0) return;
    try {
      const marked = await api.markNotificationsRead(unreadIds);
      if (marked !== unreadIds.length) {
        await loadNotifications();
        setStatus(
          marked > 0
            ? t("notifications_marked_read_partial", {
                count: marked,
                total: unreadIds.length,
              })
            : t("could_not_mark_as_read"),
        );
        return;
      }
      const markedIds = new Set(unreadIds);
      notificationItems = notificationItems.map((item) =>
        markedIds.has(item.id) ? { ...item, is_read: true } : item
      );
      setStatus(t("all_notifications_marked_read"));
    } catch (e) {
      console.error("Failed to mark all notifications read:", e);
      await loadNotifications();
      setStatus(formatApiError(e));
    }
  }

  async function loadBrowserGames() {
    try {
      browserGames = await api.getBrowserGames().catch(() => []);
    } catch (e) {
      console.error("Error loading browser games:", e);
      browserGames = [];
    }
  }

  async function loadMissionProgressions(targetAdult: boolean = isAdultMode) {
    const requestSeq = ++missionProgressionRequestSeq;
    try {
      const progressions = await api.getMissionProgressions(targetAdult);
      if (requestSeq === missionProgressionRequestSeq && isAdultMode === targetAdult) {
        missionProgressions = progressions;
      }
    } catch (e) {
      console.error("Error loading mission progressions:", e);
      noteApiFailure(e, targetAdult);
      if (requestSeq === missionProgressionRequestSeq && isAdultMode === targetAdult) {
        missionProgressions = null;
      }
    }
  }

  async function loadUpdateInfos() {
    try {
      // Only games whose installed version is behind: /v5/mygame/updateinfos alone
      // lists every owned title, which lit the badge on fully updated games.
      updateInfos = await api.getPendingUpdates().catch(() => []);
    } catch (e) {
      console.error("Error loading update infos:", e);
      updateInfos = [];
    }
  }

  async function searchCatalog(page = 1, options: { autoDepth?: number; force?: boolean } = {}) {
    // Stale-while-revalidate: paint cached data immediately, then refresh from the endpoint.
    const key = catalogCacheKey(page);
    const cached = !options.force ? catalogCache.get(key) : undefined;
    if (cached) {
      applyCatalogPage(cached);
      catalogPage = page;
    }

    // Only the newest request may write state: rapid floor / genre changes otherwise
    // let an older response overwrite the newer result.
    const seq = ++catalogRequestSeq;
    catalogLoading = !cached;
    catalogPage = page;
    try {
      const res = await api.searchStore({
        keyword: catalogKeyword.trim(),
        floor: catalogFloor,
        sort: catalogSort,
        page,
        maker: catalogMaker,
        genre: catalogGenre,
        os: catalogOsParam(),
        isAdult: isAdultMode,
      });
      if (seq !== catalogRequestSeq) return;
      const data: CatalogPage = {
        items: res.items,
        total: res.total_hit_count,
        pageTitle: res.page_title ?? null,
        makerFacets: res.maker_facets ?? [],
        genreFacets: res.genre_facets ?? [],
        page: res.page || page,
      };
      catalogCache.set(key, data);
      applyCatalogPage(data);
      catalogLoading = false;

      // Warm the next page so 次へ does not wait on the network.
      void prefetchCatalogPage(page + 1, data.total);

      // The play type / OS filters are local, so a whole page can be filtered away
      // while later pages still match. Walk forward (bounded) instead of showing an
      // empty grid next to "1 / 11".
      const depth = options.autoDepth ?? 0;
      if (
        filterCatalogItems(data.items).length === 0 &&
        depth < 3 &&
        data.total > page * CATALOG_PAGE_SIZE
      ) {
        void searchCatalog(page + 1, { autoDepth: depth + 1 });
      }
    } catch (e) {
      if (seq !== catalogRequestSeq) return;
      console.error("Error searching store:", e);
      noteApiFailure(e, isAdultMode);
      if (!cached) {
        catalogItems = [];
        catalogTotal = 0;
        catalogPageTitle = null;
        catalogMakerFacets = [];
        catalogGenreFacets = [];
      }
      setStatus(
        formatApiError(e).includes("211")
          ? t("fanza_games_content_isn_t")
          : t("search_failed", { error: formatApiError(e) })
      );
    } finally {
      if (seq === catalogRequestSeq) catalogLoading = false;
    }
  }

  /** Best-effort next-page fetch into the cache; never touches the visible state. */
  async function prefetchCatalogPage(page: number, total: number) {
    const pageCount = Math.max(1, Math.ceil(total / CATALOG_PAGE_SIZE));
    if (page > pageCount) return;
    const key = catalogCacheKey(page);
    if (catalogCache.has(key) || catalogPrefetching.has(key)) return;
    catalogPrefetching.add(key);
    try {
      const res = await api.searchStore({
        keyword: catalogKeyword.trim(),
        floor: catalogFloor,
        sort: catalogSort,
        page,
        maker: catalogMaker,
        genre: catalogGenre,
        os: catalogOsParam(),
        isAdult: isAdultMode,
      });
      catalogCache.set(key, {
        items: res.items,
        total: res.total_hit_count,
        pageTitle: res.page_title ?? null,
        makerFacets: res.maker_facets ?? [],
        genreFacets: res.genre_facets ?? [],
        page: res.page || page,
      });
    } catch {
      // Prefetch is an optimisation; the real request reports its own failure.
    } finally {
      catalogPrefetching.delete(key);
    }
  }

  function applyCatalogQuery(patch: {
    keyword?: string;
    floor?: StoreFloor;
    sort?: number;
    genre?: string;
    maker?: string;
  }) {
    if (patch.keyword !== undefined) catalogKeyword = patch.keyword;
    if (patch.floor !== undefined) catalogFloor = patch.floor;
    if (patch.sort !== undefined) catalogSort = patch.sort;
    if (patch.genre !== undefined) catalogGenre = patch.genre;
    if (patch.maker !== undefined) catalogMaker = patch.maker;
    // Different query, different pages: drop the cached ones.
    catalogCache.clear();
    void searchCatalog(1);
  }

  function applyCatalogFilter(patch: {
    playType?: "all" | "download" | "browser";
    os?: "all" | "windows" | "mac";
  }) {
    // Play type has no API parameter, so it filters the loaded page only.
    if (patch.playType !== undefined) catalogPlayType = patch.playType;
    // Supported OS is a real query parameter (`os=win|mac`): a different result set, so the
    // cached pages are stale and the catalogue restarts at page 1 like any other query.
    if (patch.os !== undefined && patch.os !== catalogOs) {
      catalogOs = patch.os;
      catalogCache.clear();
      void searchCatalog(1);
    }
  }

  /**
   * Hero tiles follow their own store route. Reusing the shared router keeps install
   * routes in the in-app sheet and browser titles in the browser window; reading the id
   * off the last path segment used to turn redirect links (`rcv.ixd.dmm.com/api/surl`) into
   * a bogus product id.
   */
  function openSubscriptionBanner(banner: RotationBanner) {
    openDmmLink(banner.link_url, banner.title, banner.image_url);
  }

  /** 「すべて見る」/ search on 遊び放題 both land on the premium floor of the catalogue. */
  function openPremiumCatalog(keyword = "") {
    activeTab = "gamelist";
    applyCatalogQuery({ floor: "premium", keyword });
  }

  let heroTimer: ReturnType<typeof setInterval> | null = null;

  function startHeroTimer() {
    stopHeroTimer();
    heroTimer = setInterval(() => {
      const len = Math.min(6, storeBanners.movie_banners.length);
      if (len > 0) {
        activeHeroIndex = (activeHeroIndex + 1) % len;
      }
    }, 5000);
  }

  function stopHeroTimer() {
    if (heroTimer) {
      clearInterval(heroTimer);
      heroTimer = null;
    }
  }

  /** Reset the loading backdrop for the slide that is now showing. */
  $effect(() => {
    void activeHeroIndex;
    heroMediaReady = false;
  });

  /** Volume/mute are the single source of truth; the element follows them. */
  $effect(() => {
    const el = heroVideoEl;
    if (!el) return;
    el.volume = heroVolume;
    el.muted = heroMuted;
    if (!heroMuted && el.paused) void el.play().catch(() => {});
  });

  $effect(() => {
    try {
      localStorage.setItem("dmm-hero-audio", JSON.stringify({ volume: heroVolume, muted: heroMuted }));
    } catch {
      /* storage can be unavailable in a sandboxed preview */
    }
  });

  function toggleHeroMute() {
    heroMuted = !heroMuted;
    if (!heroMuted && heroVolume === 0) heroVolume = 0.5;
  }

  function setHeroVolume(event: Event) {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    heroVolume = value;
    heroMuted = value === 0;
  }

  function prevHero() {
    const len = Math.min(6, storeBanners.movie_banners.length);
    if (len > 0) {
      activeHeroIndex = (activeHeroIndex - 1 + len) % len;
    }
  }

  function nextHero() {
    const len = Math.min(6, storeBanners.movie_banners.length);
    if (len > 0) {
      activeHeroIndex = (activeHeroIndex + 1) % len;
    }
  }

  onDestroy(() => {
    stopHeroTimer();
    unlistenNotifications?.();
    if (libraryPreferencesSaveTimer) clearTimeout(libraryPreferencesSaveTimer);
    for (const timer of downloadRowTimers.values()) clearTimeout(timer);
    downloadRowTimers.clear();
  });

  function setAdultMode(targetAdult: boolean, refreshContent = true) {
    if (isAdultMode === targetAdult) return;
    isAdultMode = targetAdult;
    loadRecentlyCheckedGames(targetAdult);
    staleNotice = null;
    fanzaBlocked = false;

    // Restore only the selected service's data; never leave the previous service's
    // shelves visible while the new requests are still pending.
    storeBanners = storeBannersCache.get(targetAdult) ?? {
      movie_banners: [],
      image_banners: [],
    };
    activeHeroIndex = 0;
    if (storeBannersCache.has(targetAdult)) {
      startHeroTimer();
    } else {
      stopHeroTimer();
    }
    newReleases =
      newReleasesCache.get(targetAdult) ??
      cacheLoad<HomeGameItem[]>("newReleases", targetAdult)?.value ??
      [];
    paidRanking =
      paidRankingCache.get(targetAdult) ??
      cacheLoad<HomeGameItem[]>("paidRanking", targetAdult)?.value ??
      [];
    freePopularRanking =
      freePopularCache.get(targetAdult) ??
      cacheLoad<HomeGameItem[]>("freePopular", targetAdult)?.value ??
      [];
    freeStartRanking =
      freeStartCache.get(targetAdult) ??
      cacheLoad<HomeGameItem[]>("freeStart", targetAdult)?.value ??
      [];
    genericBanners = cacheLoad<GenericBanner[]>("genericBanners", targetAdult)?.value ?? [];
    recommendGames = cacheLoad<HomeGameItem[]>("recommendGames", targetAdult)?.value ?? [];
    myGameRecommendations =
      cacheLoad<HomeGameItem[]>("myGameRecommendations", targetAdult)?.value ?? [];
    newItems =
      cacheLoad<HomeGameItem[]>(`newItems:${newItemsFloor}`, targetAdult)?.value ?? [];
    prerelease = [];

    // An error belongs to the service being left; it must not sit over the new one's page.
    subscriptionError = null;
    const cachedSubs = subscriptionCache.get(targetAdult);
    if (cachedSubs) {
      subscriptionBanners = cachedSubs.banners;
      subscriptionPicks = cachedSubs.picks;
      subscriptionRecent = cachedSubs.recent;
      subscriptionRanking = cachedSubs.ranking;
    } else {
      // No snapshot for the service being switched to: drop the previous service's
      // shelves instead of leaving DMM 遊び放題 games under the FANZA pill until the
      // new requests land (or forever, if they fail).
      subscriptionBanners = [];
      subscriptionPicks = [];
      subscriptionRecent = [];
      subscriptionRanking = [];
    }
    premiumRecent =
      cachedSubs?.recent ?? cacheLoad<HomeGameItem[]>("newItems:premium", targetAdult)?.value ?? [];
    premiumRanking =
      cachedSubs?.ranking ??
      cacheLoad<HomeGameItem[]>("subscriptionRanking", targetAdult)?.value ??
      [];
    if (missionCache.has(targetAdult)) {
      missionData = missionCache.get(targetAdult)!;
    } else {
      // Same rule as the subscription shelves: the other service's missions must not
      // stay on screen; clearing it also makes ミッション reload when it is opened.
      missionData = null;
    }
    missionProgressions = null;

    // The catalogue is per-service: maker values never overlap (「DMM GAMES」 vs
    // 「FANZA GAMES」) and a FANZA-only genre would return 0 results, so a filter must not
    // survive the switch. Clearing the page also stops the previous service's cards from
    // staying on screen under the new pill, and the bumped sequence rejects a response
    // that was already in flight for the other service.
    catalogCache.clear();
    catalogRequestSeq += 1;
    catalogItems = [];
    catalogTotal = 0;
    catalogPageTitle = null;
    catalogPage = 1;
    catalogGenre = "";
    catalogMaker = "";
    catalogGenreFacets = [];
    catalogMakerFacets = [];

    if (refreshContent) {
      // Refresh content for the selected mode in the background. The newer shelves are keyed
      // to the floor in their request body, so they must be re-fetched rather than reused.
      void loadStoreContent(targetAdult);
      void loadRecommendGames(targetAdult);
      if (activeTab === "mygames") void loadMyGameRecommendations(targetAdult);
      void loadNewItems(newItemsFloor, targetAdult);
      void loadGenericBanners(targetAdult);
      void loadPrerelease(targetAdult);
      void loadMissionProgressions(targetAdult);
      void searchCatalog(1);

      if (activeTab === "subscription") {
        void loadSubscriptionContent(targetAdult);
      } else if (activeTab === "mission") {
        void loadMissionContent(targetAdult);
      }
    }
  }

  function loadPremiumShelfData(targetAdult: boolean): Promise<PremiumShelfData> {
    const pending = premiumShelfRequests.get(targetAdult);
    if (pending) return pending;

    const recentRequest = api.getNewItems("premium", targetAdult).then(
      (recent) => {
        cacheSave("newItems:premium", recent, targetAdult);
        return { value: recent, failed: false };
      },
      (error: unknown) => {
        console.error("Error loading premium recent items:", error);
        noteApiFailure(error, targetAdult);
        const cached = cacheLoad<HomeGameItem[]>("newItems:premium", targetAdult);
        const subscription = subscriptionCache.get(targetAdult);
        return {
          value: cached?.value ?? subscription?.recent ?? [],
          failed: true,
        };
      },
    );
    const rankingRequest = api.getSubscriptionRanking(targetAdult).then(
      (ranking) => {
        cacheSave("subscriptionRanking", ranking, targetAdult);
        return { value: ranking, failed: false };
      },
      (error: unknown) => {
        console.error("Error loading subscription ranking:", error);
        noteApiFailure(error, targetAdult);
        const cached = cacheLoad<HomeGameItem[]>("subscriptionRanking", targetAdult);
        return {
          value: cached?.value ?? subscriptionCache.get(targetAdult)?.ranking ?? [],
          failed: true,
        };
      },
    );
    const request = Promise.all([recentRequest, rankingRequest]).then(([recent, ranking]) => ({
      recent: recent.value,
      ranking: ranking.value,
      recentFailed: recent.failed,
      rankingFailed: ranking.failed,
    }));
    premiumShelfRequests.set(targetAdult, request);
    void request.then(
      () => {
        if (premiumShelfRequests.get(targetAdult) === request) {
          premiumShelfRequests.delete(targetAdult);
        }
      },
      () => {
        if (premiumShelfRequests.get(targetAdult) === request) {
          premiumShelfRequests.delete(targetAdult);
        }
      },
    );
    return request;
  }

  async function loadStoreContent(targetAdult: boolean = isAdultMode) {
    const startedAt = performance.now();
    try {
      if (isAdultMode === targetAdult) {
        newReleases =
          newReleasesCache.get(targetAdult) ??
          cacheLoad<HomeGameItem[]>("newReleases", targetAdult)?.value ??
          [];
        paidRanking =
          paidRankingCache.get(targetAdult) ??
          cacheLoad<HomeGameItem[]>("paidRanking", targetAdult)?.value ??
          [];
        freePopularRanking =
          freePopularCache.get(targetAdult) ??
          cacheLoad<HomeGameItem[]>("freePopular", targetAdult)?.value ??
          [];
        freeStartRanking =
          freeStartCache.get(targetAdult) ??
          cacheLoad<HomeGameItem[]>("freeStart", targetAdult)?.value ??
          [];
        premiumRecent =
          subscriptionCache.get(targetAdult)?.recent ??
          cacheLoad<HomeGameItem[]>("newItems:premium", targetAdult)?.value ??
          [];
        premiumRanking =
          subscriptionCache.get(targetAdult)?.ranking ??
          cacheLoad<HomeGameItem[]>("subscriptionRanking", targetAdult)?.value ??
          [];
      }
      const bannersRequest = api.getStoreTopBanners(targetAdult).then(
        (banners) => {
          storeBannersCache.set(targetAdult, banners);
          if (isAdultMode === targetAdult) {
            storeBanners = banners;
            startHeroTimer();
          }
        },
        (error: unknown) => {
          console.error("Error loading store banners:", error);
          noteApiFailure(error, targetAdult);
        },
      );
      const loadShelf = async (request: Promise<HomeGameItem[]>, key: string, label: string) => {
        try {
          return { value: await request, failed: false, cachedAt: null as number | null };
        } catch (error) {
          console.error(`Error loading ${label}:`, error);
          noteApiFailure(error, targetAdult);
          const cached = cacheLoad<HomeGameItem[]>(key, targetAdult);
          return {
            value: cached?.value ?? [],
            failed: true,
            cachedAt: cached?.at ?? null,
          };
        }
      };
      const [releases, ranking, freePopular, freeStart, premium] = await Promise.all([
        loadShelf(api.getHomeNewReleases(targetAdult), "newReleases", "store releases"),
        loadShelf(api.getHomePaidRanking(targetAdult), "paidRanking", "paid ranking"),
        loadShelf(api.getFreePopularRanking(targetAdult), "freePopular", "free popular ranking"),
        loadShelf(api.getFreeStartRanking(targetAdult), "freeStart", "free start ranking"),
        loadPremiumShelfData(targetAdult),
      ]);
      await bannersRequest;
      newReleasesCache.set(targetAdult, releases.value);
      paidRankingCache.set(targetAdult, ranking.value);
      freePopularCache.set(targetAdult, freePopular.value);
      freeStartCache.set(targetAdult, freeStart.value);
      if (!releases.failed) cacheSave("newReleases", releases.value, targetAdult);
      if (!ranking.failed) cacheSave("paidRanking", ranking.value, targetAdult);
      if (!freePopular.failed) cacheSave("freePopular", freePopular.value, targetAdult);
      if (!freeStart.failed) cacheSave("freeStart", freeStart.value, targetAdult);
      const shelfFailed =
        releases.failed ||
        ranking.failed ||
        freePopular.failed ||
        freeStart.failed ||
        premium.recentFailed ||
        premium.rankingFailed;
      if (isAdultMode === targetAdult && !shelfFailed) staleNotice = null;
      if (isAdultMode === targetAdult && shelfFailed) {
        const staleAt = [releases.cachedAt, ranking.cachedAt]
          .filter((at): at is number => at !== null)
          .sort((a, b) => a - b)[0];
        if (staleAt !== undefined) markStale(t("new"), staleAt);
      }
      if (isAdultMode === targetAdult) {
        newReleases = releases.value;
        paidRanking = ranking.value;
        freePopularRanking = freePopular.value;
        freeStartRanking = freeStart.value;
        premiumRanking = premium.ranking;
        premiumRecent = premium.recent;
      }
    } catch (error) {
      console.error("Error loading store content:", error);
      noteApiFailure(error, targetAdult);
      const cachedReleases = cacheLoad<HomeGameItem[]>("newReleases", targetAdult);
      const cachedRanking = cacheLoad<HomeGameItem[]>("paidRanking", targetAdult);
      if (isAdultMode === targetAdult) {
        if (cachedReleases) newReleases = cachedReleases.value;
        if (cachedRanking) paidRanking = cachedRanking.value;
      }
      if (isAdultMode === targetAdult && cachedReleases) markStale(t("new"), cachedReleases.at);
    } finally {
      console.debug("Store content load finished", {
        adultMode: targetAdult,
        durationMs: Math.round(performance.now() - startedAt),
      });
    }
  }

  async function loadSubscriptionContent(targetAdult: boolean = isAdultMode) {
    // Every shelf is fetched independently: one failing endpoint must not blank the page.
    if (isAdultMode === targetAdult) {
      subscriptionLoading = true;
      subscriptionError = null;
    }
    let banners: RotationBanner[] = [];
    let picks: HomeGameItem[] = [];
    let premium: PremiumShelfData = {
      recent: [],
      ranking: [],
      recentFailed: false,
      rankingFailed: false,
    };
    try {
      const [b, p, shelfData] = await Promise.allSettled([
        api.getRotationBanners("premium", targetAdult),
        api.getSubscriptionPickupGames(targetAdult),
        loadPremiumShelfData(targetAdult),
      ]);
      if (b.status === "fulfilled") banners = b.value;
      else {
        console.error("Error loading subscription banners:", b.reason);
        noteApiFailure(b.reason, targetAdult);
        banners = subscriptionCache.get(targetAdult)?.banners ?? [];
      }
      if (p.status === "fulfilled") picks = p.value;
      else {
        console.error("Error loading subscription picks:", p.reason);
        noteApiFailure(p.reason, targetAdult);
        picks = subscriptionCache.get(targetAdult)?.picks ?? [];
      }
      if (shelfData.status === "fulfilled") premium = shelfData.value;
      else {
        console.error("Error loading subscription shelves:", shelfData.reason);
        noteApiFailure(shelfData.reason, targetAdult);
        const cached = subscriptionCache.get(targetAdult);
        premium = {
          recent: cached?.recent ?? [],
          ranking: cached?.ranking ?? [],
          recentFailed: true,
          rankingFailed: true,
        };
      }
      if (
        isAdultMode === targetAdult &&
        b.status === "rejected" &&
        p.status === "rejected" &&
        shelfData.status === "fulfilled" &&
        shelfData.value.recentFailed &&
        shelfData.value.rankingFailed
      ) {
        subscriptionError = t("couldn_t_load_subscription_information");
      }
    } finally {
      if (isAdultMode === targetAdult) subscriptionLoading = false;
    }
    const data: SubscriptionData = {
      banners,
      picks,
      recent: premium.recent,
      ranking: premium.ranking,
    };
    subscriptionCache.set(targetAdult, data);
    if (isAdultMode !== targetAdult) return;
    subscriptionBanners = banners;
    subscriptionPicks = picks;
    subscriptionRecent = premium.recent;
    subscriptionRanking = premium.ranking;
  }

  async function loadMissionContent(targetAdult: boolean = isAdultMode) {
    try {
      const mdata = await api.getMissionCatalog(targetAdult);
      missionCache.set(targetAdult, mdata);
      if (isAdultMode === targetAdult) {
        missionData = mdata;
      }
    } catch (e) {
      console.error("Error loading mission catalog:", e);
      noteApiFailure(e, targetAdult);
    }
    const termsRequestSeq = ++missionTermsRequestSeq;
    try {
      const terms = await api.getMissionTerms();
      if (termsRequestSeq === missionTermsRequestSeq && isAdultMode === targetAdult) {
        missionTerms = terms;
        missionTermsError = null;
      }
    } catch (e) {
      console.error("Error loading mission terms:", e);
      noteApiFailure(e, targetAdult);
      if (termsRequestSeq === missionTermsRequestSeq && isAdultMode === targetAdult) {
        missionTerms = null;
        missionTermsError = formatApiError(e);
      }
    }
    await loadMissionHeadline(targetAdult);
  }

  // Shelf snapshots live in `$XDG_CACHE_HOME/dmmgp-native/ui-cache.json`: inspectable, cleared by
  // the 設定 button, and safe to delete at any time. Writes are batched because one store refresh
  // updates several shelves at once.
  let uiCache: UiCache = {};
  let uiCacheTimer: ReturnType<typeof setTimeout> | null = null;
  let uiCacheWriteQueue: Promise<void> = Promise.resolve();
  let uiCacheSaveFailed = false;
  let genericBannerRequestSeq = 0;
  let recommendGamesRequestSeq = 0;
  let newItemsRequestSeq = 0;

  function scheduleUiCacheSave() {
    if (uiCacheTimer) clearTimeout(uiCacheTimer);
    uiCacheTimer = setTimeout(() => {
      uiCacheTimer = null;
      const snapshot = structuredClone(uiCache);
      uiCacheWriteQueue = uiCacheWriteQueue.then(async () => {
        try {
          await api.saveUiCache(snapshot);
          uiCacheSaveFailed = false;
        } catch (error) {
          console.error("Could not save the UI cache:", error);
          if (!uiCacheSaveFailed) {
            setStatus(t("could_not_save_ui_cache"), 8000);
            uiCacheSaveFailed = true;
          }
        }
      });
    }, 800);
  }

  // Last-good payloads, so a flaky VPN shows real data with an explicit "as of" marker
  // instead of silently empty shelves.
  function serviceCacheKey(key: string, targetAdult: boolean): string {
    return `${targetAdult ? "fanza" : "dmm"}:${key}`;
  }

  function cacheSave<T>(key: string, value: T, targetAdult = isAdultMode) {
    uiCache[serviceCacheKey(key, targetAdult)] = { at: Date.now(), value };
    scheduleUiCacheSave();
  }

  function cacheLoad<T>(key: string, targetAdult = isAdultMode): { at: number; value: T } | null {
    const entry = uiCache[serviceCacheKey(key, targetAdult)];
    if (!entry || typeof entry.at !== "number") return null;
    return { at: entry.at, value: entry.value as T };
  }

  async function clearShelfCache() {
    uiCache = {};
    if (uiCacheTimer) {
      clearTimeout(uiCacheTimer);
      uiCacheTimer = null;
    }
    uiCacheWriteQueue = uiCacheWriteQueue.then(async () => {
      try {
        await api.clearUiCache();
        uiCacheSaveFailed = false;
        setStatus(t("cache_cleared"));
      } catch (error) {
        console.error("Could not clear the UI cache:", error);
        setStatus(t("could_not_clear_the_cache", { error: formatApiError(error) }));
      }
    });
    await uiCacheWriteQueue;
  }

  function markStale(label: string, at: number) {
    if (!staleNotice) staleNotice = { label, at };
  }

  async function loadGenericBanners(targetAdult: boolean = isAdultMode) {
    const requestSeq = ++genericBannerRequestSeq;
    try {
      const banners = await api.getGenericBanners("storeTopLeft", 3, targetAdult);
      cacheSave("genericBanners", banners, targetAdult);
      if (requestSeq !== genericBannerRequestSeq || isAdultMode !== targetAdult) return;
      genericBanners = banners;
      staleNotice = null;
    } catch (e) {
      console.error("Error loading generic banners:", e);
      noteApiFailure(e, targetAdult);
      const cached = cacheLoad<GenericBanner[]>("genericBanners", targetAdult);
      if (requestSeq === genericBannerRequestSeq && isAdultMode === targetAdult) {
        genericBanners = cached?.value ?? [];
        if (cached) markStale(t("banners"), cached.at);
      }
    }
  }

  /** Startup お知らせ (`placement: launchPopup`). */
  async function loadLaunchNotice(targetAdult: boolean = isAdultMode) {
    if (settings.hide_launch_advertisements) {
      launchNotice = null;
      return;
    }
    try {
      const banners = await api.getGenericBanners("launchPopup", 1, targetAdult);
      if (isAdultMode === targetAdult && banners[0]?.transition?.src) {
        launchNotice = banners[0];
      }
    } catch (e) {
      // A missing or failing notice must never block startup.
      console.error("Error loading launch notice:", e);
    }
  }

  async function followLaunchNotice(url: string | null | undefined) {
    if (url) await launchExternalUrl(url);
    await closeLaunchNotice();
  }

  async function closeLaunchNotice() {
    const itemId = launchNotice?.id;
    launchNotice = null;
    if (!itemId) return;
    try {
      await api.optOutGenericBanner(itemId);
    } catch (e) {
      console.error("Could not opt out of the startup notice:", e);
      setStatus(
        t("could_not_hide_startup_notice", { error: formatApiError(e) }),
        9000,
      );
    }
  }

  async function loadRecommendGames(targetAdult: boolean = isAdultMode) {
    const requestSeq = ++recommendGamesRequestSeq;
    try {
      const games = await api.getRecommendGames(
        targetAdult ? "storeTopAdult" : "storeTopGeneral",
        10,
        targetAdult
      );
      cacheSave("recommendGames", games, targetAdult);
      if (requestSeq !== recommendGamesRequestSeq || isAdultMode !== targetAdult) return;
      recommendGames = games;
      staleNotice = null;
    } catch (e) {
      console.error("Error loading recommendations:", e);
      noteApiFailure(e, targetAdult);
      const cached = cacheLoad<HomeGameItem[]>("recommendGames", targetAdult);
      if (requestSeq === recommendGamesRequestSeq && isAdultMode === targetAdult) {
        recommendGames = cached?.value ?? [];
        if (cached) markStale(t("recommended"), cached.at);
      }
    }
  }

  async function loadMyGameRecommendations(targetAdult: boolean = isAdultMode): Promise<void> {
    const cached = cacheLoad<HomeGameItem[]>("myGameRecommendations", targetAdult);
    if (isAdultMode === targetAdult) myGameRecommendations = cached?.value ?? [];
    if (myGameRecommendationsLoaded.has(targetAdult)) return;

    const pending = myGameRecommendationRequests.get(targetAdult);
    if (pending) {
      await pending;
      return;
    }

    const request = (async () => {
      try {
        const items = await api.getRecommendGames(
          targetAdult ? "myGameAdult" : "myGameGeneral",
          10,
          targetAdult,
        );
        cacheSave("myGameRecommendations", items, targetAdult);
        myGameRecommendationsLoaded.add(targetAdult);
        if (isAdultMode === targetAdult) myGameRecommendations = items;
      } catch (e) {
        console.error("Error loading My Games recommendations:", e);
        noteApiFailure(e, targetAdult);
        if (cached) {
          myGameRecommendationsLoaded.add(targetAdult);
          if (isAdultMode === targetAdult) {
            myGameRecommendations = cached.value;
            markStale(t("recommended"), cached.at);
          }
        }
      }
    })();

    myGameRecommendationRequests.set(targetAdult, request);
    try {
      await request;
    } finally {
      if (myGameRecommendationRequests.get(targetAdult) === request) {
        myGameRecommendationRequests.delete(targetAdult);
      }
    }
  }

  async function loadPrerelease(targetAdult: boolean = isAdultMode) {
    try {
      const list = await api.getPrerelease(targetAdult).catch((e: unknown) => {
        noteApiFailure(e, targetAdult);
        return [] as HomeGameItem[];
      });
      if (isAdultMode === targetAdult) prerelease = list;
    } catch (e) {
      console.error("Error loading prerelease shelf:", e);
    }
  }

  async function loadNewItems(
    floor: "free" | "paid" = newItemsFloor,
    targetAdult: boolean = isAdultMode
  ) {
    const requestSeq = ++newItemsRequestSeq;
    if (isAdultMode === targetAdult) {
      newItemsFloor = floor;
      newItems = cacheLoad<HomeGameItem[]>(`newItems:${floor}`, targetAdult)?.value ?? [];
    }
    try {
      const items = await api.getNewItems(floor, targetAdult);
      cacheSave(`newItems:${floor}`, items, targetAdult);
      if (
        requestSeq !== newItemsRequestSeq ||
        isAdultMode !== targetAdult ||
        newItemsFloor !== floor
      ) {
        return;
      }
      newItems = items;
      staleNotice = null;
    } catch (e) {
      console.error("Error loading new items:", e);
      noteApiFailure(e, targetAdult);
      const cached = cacheLoad<HomeGameItem[]>(`newItems:${floor}`, targetAdult);
      if (
        requestSeq === newItemsRequestSeq &&
        isAdultMode === targetAdult &&
        newItemsFloor === floor
      ) {
        newItems = cached?.value ?? [];
        if (cached) markStale(t("new_items"), cached.at);
      }
    }
  }

  /** Standard mission details use a modal; catalog/step-up details use the in-page panel. */
  async function openMissionDetail(mission: { id: string; labels?: string[] }) {
    const rewardType = mission.labels?.includes("stepup") ? "catalog" : "mission";
    let requestSeq: number;
    if (rewardType === "catalog") {
      closeMissionDetail();
      requestSeq = ++missionDetailPanelRequestSeq;
      missionDetailPanel = null;
      missionDetailPanelOpen = true;
      missionDetailPanelError = null;
      missionDetailPanelLoading = true;
    } else {
      closeMissionDetailPanel();
      requestSeq = ++missionDetailRequestSeq;
      missionDetail = null;
      missionDetailError = null;
      missionDetailLoading = true;
    }
    try {
      const detail = await fetchMissionDetail(mission.id, rewardType);
      if (rewardType === "catalog" && requestSeq === missionDetailPanelRequestSeq) {
        missionDetailPanel = detail;
      } else if (rewardType === "mission" && requestSeq === missionDetailRequestSeq) {
        missionDetail = detail;
      }
    } catch (e) {
      if (rewardType === "catalog" && requestSeq === missionDetailPanelRequestSeq) {
        missionDetailPanelError = formatApiError(e);
      } else if (rewardType === "mission" && requestSeq === missionDetailRequestSeq) {
        missionDetailError = formatApiError(e);
      }
    } finally {
      if (rewardType === "catalog" && requestSeq === missionDetailPanelRequestSeq) {
        missionDetailPanelLoading = false;
      } else if (rewardType === "mission" && requestSeq === missionDetailRequestSeq) {
        missionDetailLoading = false;
      }
    }
  }

  async function openMissionStepDetail(mission: MissionDetail) {
    const requestSeq = ++missionDetailRequestSeq;
    missionDetail = null;
    missionDetailError = null;
    missionDetailLoading = true;
    try {
      const detail = await fetchMissionDetail(mission.id, mission.reward_type);
      if (requestSeq === missionDetailRequestSeq) missionDetail = detail;
    } catch (e) {
      if (requestSeq === missionDetailRequestSeq) missionDetailError = formatApiError(e);
    } finally {
      if (requestSeq === missionDetailRequestSeq) missionDetailLoading = false;
    }
  }

  function fetchMissionDetail(missionId: string, rewardType: MissionDetail["reward_type"]) {
    return rewardType === "catalog"
      ? api.getMissionCatalogDetail(missionId, isAdultMode)
      : api.getMissionDetail(missionId, isAdultMode);
  }

  function closeMissionDetail() {
    missionDetailRequestSeq += 1;
    missionDetail = null;
    missionDetailError = null;
    missionDetailLoading = false;
  }

  function closeMissionDetailPanel() {
    missionDetailPanelRequestSeq += 1;
    missionDetailPanel = null;
    missionDetailPanelOpen = false;
    missionDetailPanelLoading = false;
    missionDetailPanelError = null;
  }

  async function challengeMission(mission: MissionDetail) {
    if (!mission.is_button_visible || !mission.link || mission.is_locked || missionChallenging) return;
    const activeModalDetail = missionDetail;
    const activePanelDetail = missionDetailPanel;
    const activeModalRequestSeq = missionDetailRequestSeq;
    const activePanelRequestSeq = missionDetailPanelRequestSeq;
    missionChallenging = true;
    missionDetailError = null;
    missionDetailPanelError = null;
    void openExternalUrl(mission.link);
    try {
      if (mission.action) {
        await api.sendMissionUserAction(mission.action.id, mission.action.action_key);
      }
      await new Promise((resolve) => setTimeout(resolve, 1000));
      if (
        activeModalDetail &&
        missionDetail?.id === activeModalDetail.id &&
        missionDetailRequestSeq === activeModalRequestSeq
      ) {
        const detail = await fetchMissionDetail(activeModalDetail.id, activeModalDetail.reward_type);
        if (missionDetailRequestSeq === activeModalRequestSeq && missionDetail?.id === detail.id) {
          missionDetail = detail;
        }
      }
      if (
        activePanelDetail &&
        missionDetailPanelOpen &&
        missionDetailPanel?.id === activePanelDetail.id &&
        missionDetailPanelRequestSeq === activePanelRequestSeq
      ) {
        const detail = await fetchMissionDetail(
          activePanelDetail.id,
          activePanelDetail.reward_type,
        );
        if (
          missionDetailPanelRequestSeq === activePanelRequestSeq &&
          missionDetailPanelOpen &&
          missionDetailPanel?.id === detail.id
        ) {
          missionDetailPanel = detail;
        }
      }
    } catch (e) {
      const error = formatApiError(e);
      if (
        activeModalDetail &&
        missionDetail?.id === activeModalDetail.id &&
        missionDetailRequestSeq === activeModalRequestSeq
      ) {
        missionDetailError = error;
      }
      if (
        activePanelDetail &&
        missionDetailPanelOpen &&
        missionDetailPanel?.id === activePanelDetail.id &&
        missionDetailPanelRequestSeq === activePanelRequestSeq
      ) {
        missionDetailPanelError = error;
      }
    } finally {
      missionChallenging = false;
    }
  }

  /** The sheet and claim-result notification share this localized wording. */
  function missionRewardLabel(reward: {
    m_medal: number;
    dmm_point: number;
    gr_point: number;
  }): string {
    const parts: string[] = [];
    if (reward.m_medal) {
      parts.push(t("mission_medal_amount", { amount: reward.m_medal }));
    }
    if (reward.dmm_point) {
      parts.push(t("mission_dmm_point_amount", { amount: reward.dmm_point }));
    }
    if (reward.gr_point) {
      parts.push(t("mission_gr_point_amount", { amount: reward.gr_point }));
    }
    return parts.join(" / ") || t("none");
  }

  function missionRewardStatus(reward: MissionClaimReward): string {
    return t(
      reward.partially_failed ? "mission_rewards_partially_received" : "reward_received",
      { reward: missionRewardLabel(reward) }
    );
  }

  /** 受取 — account-changing, so only from an explicit mission button. */
  async function claimMissionReward(mission: MissionDetail) {
    if (!mission.is_claimable || mission.is_locked || missionClaiming) return;
    const activeModalDetail = missionDetail;
    const activePanelDetail = missionDetailPanel;
    const activeModalRequestSeq = missionDetailRequestSeq;
    const activePanelRequestSeq = missionDetailPanelRequestSeq;
    missionClaiming = true;
    missionDetailError = null;
    missionDetailPanelError = null;
    try {
      const reward: MissionClaimReward = await api.claimMissionReward(
        mission.id,
        mission.reward_type,
      );
      setStatus(missionRewardStatus(reward));
      if (
        activeModalDetail &&
        missionDetail?.id === activeModalDetail.id &&
        missionDetailRequestSeq === activeModalRequestSeq
      ) {
        const detail = await fetchMissionDetail(activeModalDetail.id, activeModalDetail.reward_type);
        if (missionDetailRequestSeq === activeModalRequestSeq && missionDetail?.id === detail.id) {
          missionDetail = detail;
        }
      }
      if (
        activePanelDetail &&
        missionDetailPanelOpen &&
        missionDetailPanel?.id === activePanelDetail.id &&
        missionDetailPanelRequestSeq === activePanelRequestSeq
      ) {
        const detail = await fetchMissionDetail(
          activePanelDetail.id,
          activePanelDetail.reward_type,
        );
        if (
          missionDetailPanelRequestSeq === activePanelRequestSeq &&
          missionDetailPanelOpen &&
          missionDetailPanel?.id === detail.id
        ) {
          missionDetailPanel = detail;
        }
      }
      await loadMissionContent(isAdultMode);
    } catch (e) {
      const error = formatApiError(e);
      if (
        activeModalDetail &&
        missionDetail?.id === activeModalDetail.id &&
        missionDetailRequestSeq === activeModalRequestSeq
      ) {
        missionDetailError = error;
      }
      if (
        activePanelDetail &&
        missionDetailPanelOpen &&
        missionDetailPanel?.id === activePanelDetail.id &&
        missionDetailPanelRequestSeq === activePanelRequestSeq
      ) {
        missionDetailPanelError = error;
      }
    } finally {
      missionClaiming = false;
    }
  }

  function claimCurrentMissionReward() {
    if (missionDetail) void claimMissionReward(missionDetail);
  }

  async function claimAllMissionRewards() {
    if (missionClaimAll) return;
    missionClaimAll = true;
    try {
      const reward: MissionClaimReward = await api.claimMissionCatalogRewards(isAdultMode);
      setStatus(missionRewardStatus(reward));
      await loadMissionContent(isAdultMode);
    } catch (e) {
      setStatus(formatApiError(e));
    } finally {
      missionClaimAll = false;
    }
  }

  async function claimMissionPanelRewards() {
    const activeDetail = missionDetailPanel;
    if (!activeDetail?.show_reward_bulk_claim_banner || missionClaimAll) return;
    const requestSeq = missionDetailPanelRequestSeq;
    missionClaimAll = true;
    missionDetailPanelError = null;
    try {
      const reward = await api.claimMissionReward(activeDetail.id, "catalog");
      setStatus(missionRewardStatus(reward));
      if (
        missionDetailPanelOpen &&
        missionDetailPanel?.id === activeDetail.id &&
        missionDetailPanelRequestSeq === requestSeq
      ) {
        const detail = await fetchMissionDetail(activeDetail.id, "catalog");
        if (
          missionDetailPanelOpen &&
          missionDetailPanel?.id === detail.id &&
          missionDetailPanelRequestSeq === requestSeq
        ) {
          missionDetailPanel = detail;
        }
      }
      await loadMissionContent(isAdultMode);
    } catch (e) {
      if (
        missionDetailPanelOpen &&
        missionDetailPanel?.id === activeDetail.id &&
        missionDetailPanelRequestSeq === requestSeq
      ) {
        missionDetailPanelError = formatApiError(e);
      }
    } finally {
      missionClaimAll = false;
    }
  }

  async function loadMissionHeadline(targetAdult: boolean = isAdultMode) {
    try {
      const headline = await api.getMissionHeadline(targetAdult);
      if (isAdultMode === targetAdult) {
        missionHeadline = headline;
      }
    } catch (e) {
      console.error("Error loading mission headline:", e);
      if (isAdultMode === targetAdult) {
        missionHeadline = null;
      }
    }
  }

  async function loadUserRank() {
    try {
      userRank = await api.getUserRank();
    } catch (e) {
      console.error("Error loading user rank:", e);
      userRank = null;
    }
  }

  async function loadGames() {
    try {
      games = await api.getMyGames();
      const currentGames = games;
      const [, installedIds] = await Promise.all([
        refreshGameConfigs(),
        api.checkGamesInstalled(currentGames.map((game) => game.product_id)),
      ]);
      installedSet = new Set(installedIds);
    } catch (e) {
      console.error("Failed to load games:", e);
      if (isAuthExpired(e)) {
        loginError = formatApiError(e);
        showLoginModal = true;
      }
    }
  }

  function isCheckoutPaymentUrl(url: URL): boolean {
    const host = url.hostname.toLowerCase();
    const isDmmHost =
      host === "dmm.com" ||
      host.endsWith(".dmm.com") ||
      host === "dmm.co.jp" ||
      host.endsWith(".dmm.co.jp");
    if (!isDmmHost) return false;
    const blockedSegments = new Set([
      "billing",
      "cashier",
      "charge",
      "checkout",
      "pay",
      "payment",
      "purchase",
    ]);
    if (host.split(".").some((segment) => blockedSegments.has(segment))) return true;

    let path = url.pathname;
    try {
      path = decodeURIComponent(path);
    } catch {
      return true;
    }
    return path
      .split("/")
      .some((segment) => blockedSegments.has(segment.toLowerCase()));
  }

  /** Validates external destinations and keeps DMM payment routes inside the blocking modal. */
  async function launchExternalUrl(rawUrl: string) {
    let url: URL;
    try {
      url = new URL(rawUrl);
    } catch {
      setStatus(t("couldn_t_resolve_the_link"));
      return;
    }
    if (url.protocol !== "http:" && url.protocol !== "https:") {
      setStatus(t("couldn_t_resolve_the_link"));
      return;
    }
    if (isCheckoutPaymentUrl(url)) {
      showPurchaseDisabledModal({
        isAdult: url.hostname.toLowerCase().endsWith(".co.jp") || isAdultMode,
      });
      return;
    }
    try {
      await api.openExternalUrl(url.href);
    } catch (e) {
      if (e === "checkout_payment_disabled") {
        showPurchaseDisabledModal();
        return;
      }
      window.open(url.href, "_blank", "noopener,noreferrer");
    }
  }

  async function openBrowserGameWindow(url: string, title?: string | null, productId?: string | null) {
    try {
      await api.openBrowserGameWindow(url, title ?? undefined, productId ?? undefined);
    } catch (e) {
      await launchExternalUrl(url);
    }
  }

  async function launchBrowserLibraryGame(bg: BrowserGame) {
    const directPlayUrl = bg.is_adult
      ? `https://play.games.dmm.co.jp/game/${bg.product_id}`
      : `https://play.games.dmm.com/game/${bg.product_id}`;
    let targetUrl = directPlayUrl;
    if (bg.game_type) {
      try {
        const apiUrl = await api.launchBrowserGame(bg.product_id, bg.game_type);
        // `/v5/launch/browsergame` still returns legacy `netgame_s` URLs that redirect to the
        // DMM top page; keep it only when it is already a direct play URL.
        if (apiUrl && !apiUrl.includes("/netgame_s/") && !apiUrl.includes("/detail/")) {
          targetUrl = apiUrl;
        }
      } catch {
        // Fall back to the direct play.games.dmm.{com,co.jp}/game/<id> URL.
      }
    }
    await openBrowserGameWindow(targetUrl, bg.title, bg.product_id);
  }

  /** Opens a catalogue title in the in-app detail view instead of a 404 web page. */
  function openInternalProduct(
    productId: string,
    isAdult: boolean,
    title?: string | null,
    image?: string | null,
    floor?: string | null
  ) {
    if (!productId) return;
    const id = productId.toLowerCase();
    const known = games.find((g) => g.product_id.toLowerCase() === id);
    // Use the cover art the list surfaces already show (catalogue, shelves) instead of
    // letting the detail flyout fall back to the first carousel screenshot.
    const knownStore = [catalogItems, newReleases, paidRanking, prerelease, recommendGames, newItems]
      .flat()
      .find((entry) => entry.product_id.toLowerCase() === id);
    const resolvedImage = known?.package_image_url || knownStore?.image_url || null;
    const resolvedTitle = title || known?.title || knownStore?.title || productId;
    const resolvedAdult = isAdult || !!known?.is_adult;
    showDetailGame = {
      product_id: productId,
      title: resolvedTitle,
      image_url: resolvedImage || image || null,
      comment: null,
      price: null,
      discount_rate: null,
      is_adult: resolvedAdult,
      tags: [],
      maker: null,
      platform_name: knownStore?.platform_name ?? null,
      link_type: knownStore?.link_type ?? null,
      // Deep links carry the floor in their path (`/detail/<floor>/<id>`); keep it
      // so the type chip is right before the product detail finishes loading.
      floor: floor || null,
    };
    if (!resolvedImage) {
      const searchFloor: StoreFloor =
        floor === "free" || floor === "paid" || floor === "premium" ? floor : "home";
      void api
        .searchStore({
          keyword: resolvedTitle,
          floor: searchFloor,
          sort: 0,
          page: 1,
          isAdult: resolvedAdult,
        })
        .then((res) => {
          const match = res.items.find((entry) => entry.product_id.toLowerCase() === id);
          if (match?.image_url && showDetailGame?.product_id.toLowerCase() === id) {
            showDetailGame = { ...showDetailGame, image_url: match.image_url };
          }
        })
        .catch(() => {});
    }
  }

  const { openDmmLink, openExternalUrl, handleBannerNavigation, handleUriScheme } =
    createDmmLinkRouter({
      getAdultMode: () => isAdultMode,
      getGames: () => games,
      translate: (key) => t(key),
      setStatus,
      openInternalProduct,
      triggerLaunch,
      setActiveTab: (tab) => (activeTab = tab),
      setAdultMode,
      showMissionModal: () => (showMissionModal = true),
      setAuthCodeInput: (code) => (authCodeInput = code),
      submitAuthCode,
      openDownloadModalForGame,
      openBrowserGameWindow,
      launchExternalUrl,
    });

  /** The pasted value may be a redirect URL; the backend wants the bare `code` parameter. */
  function authCodeFrom(input: string): string {
    const trimmed = input.trim();
    if (!trimmed.includes("code=")) return trimmed;
    const urlParams = new URLSearchParams(trimmed.split("?")[1] || trimmed);
    return urlParams.get("code") || trimmed;
  }

  /** Fetches the sign-in URL. Shared by the login dialog and the first-run wizard. */
  async function requestLoginUrl(): Promise<string> {
    loginError = "";
    authCodeInput = "";
    try {
      loginUrl = await api.getLoginUrl();
    } catch (e) {
      loginError = formatApiError(e);
      loginUrl = "";
    }
    return loginUrl;
  }

  async function openLoginDialog() {
    await requestLoginUrl();
    showLoginModal = true;
  }

  async function syncAccountStartupPage() {
    if (!userSession.access_token || !settingsLoaded) return;
    try {
      const page = await api.getAccountStartupPage();
      if (
        !page ||
        (settings.default_page !== "store" && settings.default_page !== "mygames") ||
        settings.default_page === page
      ) {
        return;
      }
      settings.default_page = page;
      await api.saveSettings(settings);
    } catch (error) {
      console.error("Could not sync the account startup page:", error);
      setStatus(
        t("could_not_sync_startup_page", { error: formatApiError(error) }),
        9000,
      );
    }
  }

  /** Redeems the code and reloads everything that depends on the account.
      Returns false (with `loginError` set) so the wizard can stay on its account step. */
  async function completeLogin(rawCode: string): Promise<boolean> {
    loginError = "";
    try {
      await api.issueToken(authCodeFrom(rawCode));
      libraryPreferencesLoaded = false;
      userSession = await api.refreshUserInfo();
      await loadLibraryViewPreferences();
      void checkDocumentAgreement();
      void syncAccountStartupPage();
      setAdultMode(userSession.is_store_start_to_adult ?? false, false);
      loadRecentlyCheckedGames();
      // The session may now belong to a different account than the cached shelves.
      resetAccountScopedView();
      await loadGames();
      await restoreDownloadQueue();
      await loadStoreContent();
      return true;
    } catch (e) {
      loginError = formatApiError(e);
      return false;
    }
  }

  async function submitAuthCode() {
    if (authenticating) return;
    authenticating = true;
    try {
      if (await completeLogin(authCodeInput)) showLoginModal = false;
    } finally {
      authenticating = false;
    }
  }

  /** Open OAuth login inside an in-app webview sharing the browser-game cookie store,
      falling back to the external browser if the webview window fails. */
  async function openInAppLogin(url: string) {
    try {
      await api.openLoginWindow(url);
    } catch {
      await launchExternalUrl(url);
    }
  }

  /** First-run wizard: fetch the URL and open it in the shared-cookie login webview. */
  async function startOnboardingLogin() {
    const url = await requestLoginUrl();
    if (url) await openInAppLogin(url);
  }

  async function handleLogout() {
    try {
      await api.logout();
    } catch (e) {
      // Clearing the view anyway would hide that the session file is still on disk.
      setStatus(formatApiError(e));
      return;
    }
    userSession = {
      access_token: null,
      user_id: null,
      nickname: null,
      email: null,
      games_id: null,
      avatar_image_url: null,
      point: null,
      chip: null,
    };
    libraryPreferencesLoaded = false;
    await loadLibraryViewPreferences();
    loadRecentlyCheckedGames();
    documentAgreementCheckSequence += 1;
    documentAgreementPrompt = null;
    documentAgreementCheckError = null;
    documentAgreementSubmitError = null;
    documentAgreementAccepted = false;
    games = [];
    selectedGame = null;
    showUserDropdown = false;
    resetAccountScopedView();
  }

  /** Missions, rank, notifications and the subscription shelves are per-account. Clearing them
   *  on sign-in as well as sign-out keeps one account's data from leaking through the mode
   *  caches when a different account signs in on the same machine. */
  function resetAccountScopedView() {
    missionData = null;
    missionDetail = null;
    missionDetailError = null;
    closeMissionDetailPanel();
    missionHeadline = null;
    missionProgressions = null;
    userRank = null;
    notificationItems = [];
    notificationError = null;
    missionCache.clear();
    subscriptionCache.clear();
    subscriptionBanners = [];
    subscriptionPicks = [];
    subscriptionRecent = [];
    subscriptionRanking = [];
  }

  async function loadDevices() {
    refreshingDevices = true;
    hardwareError = null;
    try {
      hardware = await api.getHardwareList();
    } catch (e) {
      hardwareError = formatApiError(e);
    } finally {
      refreshingDevices = false;
    }
  }

  async function sendDeviceAuthCode() {
    deviceAuthBusy = true;
    deviceAuthError = null;
    try {
      await api.sendHardwareAuthCode();
      setStatus(t("device_auth_code_sent"));
    } catch (e) {
      deviceAuthError = formatApiError(e);
    } finally {
      deviceAuthBusy = false;
    }
  }

  async function registerCurrentDevice() {
    deviceAuthBusy = true;
    deviceAuthError = null;
    try {
      await api.registerHardware(deviceName, deviceAuthCode);
      deviceAuthCode = "";
      await loadDevices();
      setStatus(t("authentication_complete"));
    } catch (e) {
      deviceAuthError = formatApiError(e);
    } finally {
      deviceAuthBusy = false;
    }
  }

  async function removeAuthorizedDevice(device: HardwareInfo) {
    if (
      !(await showAppConfirm(
        t("remove_authorized_device_confirm", {
          name: device.name || t("authenticated_device"),
        }),
      ))
    ) {
      return;
    }
    deviceAuthBusy = true;
    deviceAuthError = null;
    try {
      await api.rejectHardware(device.id);
      await loadDevices();
      setStatus(t("device_removed"));
    } catch (e) {
      deviceAuthError = formatApiError(e);
    } finally {
      deviceAuthBusy = false;
    }
  }

  async function setDeviceAuthenticationAll(enabled: boolean) {
    deviceAuthBusy = true;
    deviceAuthError = null;
    try {
      await api.updateDeviceAuthenticationSetting(enabled);
      userSession = { ...userSession, is_device_authentication_all: enabled };
      setStatus(t("device_settings_updated"));
    } catch (e) {
      deviceAuthError = formatApiError(e);
    } finally {
      deviceAuthBusy = false;
    }
  }

  async function setAccountPlayerPreference(
    preference: "background" | "minimize",
    enabled: boolean,
  ) {
    deviceAuthBusy = true;
    deviceAuthError = null;
    try {
      if (preference === "background") {
        await api.updateAllowBackgroundProcess(enabled);
        userSession = { ...userSession, is_allow_background_process: enabled };
      } else {
        await api.updateAllowMinimizeOnLaunch(enabled);
        userSession = { ...userSession, is_allow_minimize_on_launch: enabled };
      }
      setStatus(t("device_settings_updated"));
    } catch (error) {
      deviceAuthError = formatApiError(error);
    } finally {
      deviceAuthBusy = false;
    }
  }

  function openSettingsTab(tab: "app" | "device" | "game") {
    settingsTab = tab;
    // 自動起動 can be turned off outside the app; reflect the real file state, unless the
    // user already toggled it while the check was in flight.
    if (tab === "app") {
      const asked = settings.autostart_enabled;
      void api
        .getAutostartState()
        .then((enabled) => {
          if (settings.autostart_enabled === asked) settings.autostart_enabled = enabled;
        })
        .catch(() => {});
    }
    if (tab === "device" && !hardware && !refreshingDevices) void loadDevices();
    if (tab === "game") void loadD3dStatus();
    if (tab === "app") {
      void loadDiagnostics();
      if (!notificationConfig && !notificationConfigLoading) void loadNotificationConfig();
    }
  }

  /** Runner, prefix and paths for the 診断 section; no session data is included. */
  async function loadDiagnostics() {
    diagnostics = await api.getDiagnostics().catch(() => null);
  }

  /** The layers depend on the saved runner and prefix, so re-read them from the backend. */
  async function loadD3dStatus() {
    d3dStatus = await api.getD3dStatus().catch(() => d3dStatus);
  }

  async function updateStoreStartPreference(enabled: boolean) {
    if (storeServicePreferenceSaving || userSession.is_store_start_to_adult === enabled) return;
    const previous = userSession.is_store_start_to_adult ?? false;
    storeServicePreferenceSaving = true;
    userSession = { ...userSession, is_store_start_to_adult: enabled };
    try {
      await api.updateStoreStartToAdult(enabled);
    } catch (e) {
      userSession = { ...userSession, is_store_start_to_adult: previous };
      setStatus(formatApiError(e));
    } finally {
      storeServicePreferenceSaving = false;
    }
  }

  /** FANZA selection requires confirmation; the caller chooses current vs next-start service. */
  function requestAdultMode(purpose: "current" | "startup" = "current") {
    if (purpose === "current" ? isAdultMode : userSession.is_store_start_to_adult === true) return;
    if (settings.skip_fanza_warning) {
      serviceRadioVersion += 1;
      if (purpose === "current") setAdultMode(true);
      else void updateStoreStartPreference(true);
      return;
    }
    fanzaWarningPurpose = purpose;
    fanzaDontAskAgain = false;
    fanzaWarningOpen = true;
  }

  function confirmAdultMode() {
    fanzaWarningOpen = false;
    if (fanzaDontAskAgain && !settings.skip_fanza_warning) {
      settings.skip_fanza_warning = true;
      void api.saveSettings(settings).catch((e) => console.error("saveSettings error:", e));
    }
    serviceRadioVersion += 1;
    if (fanzaWarningPurpose === "current") setAdultMode(true);
    else void updateStoreStartPreference(true);
    fanzaWarningPurpose = "current";
  }

  function cancelAdultMode() {
    fanzaWarningOpen = false;
    fanzaWarningPurpose = "current";
    serviceRadioVersion += 1;
  }

  function selectOnboardingService(adult: boolean) {
    setAdultMode(adult);
    void updateStoreStartPreference(adult);
  }

  async function finishOnboarding() {
    settings.onboarding_complete = true;
    try {
      await api.saveSettings(settings);
      showOnboarding = false;
      setStatus(t("first_time_setup_completed"));
    } catch (e) {
      // Keep the wizard (and the flag) so a failed autostart write is not silently swallowed.
      settings.onboarding_complete = false;
      void showAppAlert(t("couldn_t_save_settings", { error: formatApiError(e) }));
    }
  }

  async function skipOnboarding() {
    const previous = settings.onboarding_complete;
    settings.onboarding_complete = true;
    showOnboarding = false;
    try {
      await api.saveSettings(settings);
    } catch (e) {
      settings.onboarding_complete = previous;
      void showAppAlert(t("couldn_t_save_settings", { error: formatApiError(e) }));
    }
  }

  async function saveAppSettings() {
    try {
      await api.saveSettings(settings);
    } catch (e) {
      void showAppAlert(t("couldn_t_save_settings", { error: formatApiError(e) }));
      return;
    }
    if (settings.hide_launch_advertisements) launchNotice = null;

    if (
      userSession.access_token &&
      (settings.default_page === "store" || settings.default_page === "mygames")
    ) {
      try {
        await api.setAccountStartupPage(settings.default_page);
      } catch (e) {
        void showAppAlert(t("could_not_sync_startup_page", { error: formatApiError(e) }));
        return;
      }
    }

    showSettingsModal = false;
    setStatus(t("saved_environment_settings"));
  }

  async function handleBrowseGlobalWinePrefix() {
    try {
      const selected = await api.selectInstallDirectory(settings.default_wine_prefix || null);
      if (selected) {
        settings.default_wine_prefix = selected;
      }
    } catch (e) {
      console.error("Browse prefix error:", e);
    }
  }

  async function openWinetricksGui(productId: string | null = null) {
    try {
      await api.openWinetricksGui(productId);
    } catch (e) {
      void showAppAlert(t("winetricks_gui_launch_error", { error: formatApiError(e) }));
    }
  }

  /** The layers follow the per-game runner when `productId` is set, the global settings otherwise. */
  async function loadGameD3dStatus(productId: string) {
    gameD3dStatus = await api.getD3dStatus(productId).catch(() => null);
  }

  function toggleEnvPreset(
    target: Record<string, string>,
    vars: Record<string, string>,
    active: boolean
  ) {
    if (active) {
      for (const key of Object.keys(vars)) {
        delete target[key];
      }
    } else {
      Object.assign(target, vars);
    }
  }

  async function createDedicatedGamePrefix() {
    if (!editingGame || !editingGameConfig) return;
    try {
      const path = await api.getDefaultGamePrefix(editingGame.product_id);
      editingGameConfig.wine_prefix = path;
      await api.saveGameConfig(editingGameConfig);
      await loadGameD3dStatus(editingGame.product_id);
      gamePrefixStatus = t("dedicated_prefix_set", { path });
    } catch (e) {
      gamePrefixStatus = formatApiError(e);
    }
  }

  async function backupGameSavedata() {
    if (!editingGame || gamePrefixBusy) return;
    gamePrefixBusy = true;
    gamePrefixStatus = t("backing_up_savedata");
    try {
      const archive = await api.backupPrefixSavedata(editingGame.product_id);
      gamePrefixStatus = t("backup_complete", { path: archive });
    } catch (e) {
      gamePrefixStatus = formatApiError(e);
    } finally {
      gamePrefixBusy = false;
    }
  }

  async function verifyEditingGameFiles() {
    if (!editingGame || gameVerifyBusy) return;
    gameVerifyBusy = true;
    gameVerifyResult = null;
    gameVerifyError = "";
    try {
      gameVerifyResult = await api.verifyGameFiles(
        editingGame.product_id,
        editingGame.game_type || "GCL"
      );
    } catch (e) {
      gameVerifyError = formatApiError(e);
    } finally {
      gameVerifyBusy = false;
    }
  }

  async function installGameWinetricksVerb(verb: string) {
    if (!editingGame || gamePrefixBusy) return;
    const productId = editingGame.product_id;
    gamePrefixBusy = true;
    gamePrefixStatus = t("installing", { name: verb });
    const unlisten = await listen<string>("winetricks-progress", (event) => {
      if (event.payload) {
        gamePrefixStatus = event.payload.slice(0, 120);
      }
    });
    try {
      const output = await api.runWinetricksVerb(verb, productId);
      gamePrefixStatus = t("done", { message: output.slice(0, 80) });
      await loadGameD3dStatus(productId);
    } catch (e) {
      gamePrefixStatus = t("error", { message: formatApiError(e) });
    } finally {
      unlisten();
      gamePrefixBusy = false;
    }
  }

  /**
   * Deletes the prefix and rebuilds it for the selected runner: Wine is booted immediately, while
   * Proton/UMU seed a fresh prefix on the next launch. Nothing is kept as a backup.
   */
  async function resetWinePrefix(productId: string | null = null) {
    if (!(await showAppConfirm(t("recreate_this_prefix_the_existing")))) return;
    try {
      const result = await api.resetWinePrefix(productId);
      setStatus(
        t(
          result.initialized
            ? "prefix_recreated_a_fresh_environment"
            : "prefix_deleted_rebuilt_next_launch",
        ),
      );
      if (productId) {
        await loadGameD3dStatus(productId);
      } else {
        await loadD3dStatus();
      }
    } catch (e) {
      void showAppAlert(t("could_not_recreate_the_prefix", { detail: formatApiError(e) }));
    }
  }

  async function openDownloadModalForGame(game: GameItem) {
    downloadTargetGame = game;
    downloadAgreements = [];
    downloadAgreementAccepted = false;
    downloadAgreementsOpen = false;
    downloadAgreementsError = null;
    downloadAgreementsLoading = true;
    void api
      .getGameAgreements(game.product_id)
      .then((list) => {
        if (downloadTargetGame?.product_id !== game.product_id) return;
        downloadAgreements = list;
        downloadAgreementsOpen = list.length > 0;
      })
      .catch((e) => {
        if (downloadTargetGame?.product_id !== game.product_id) return;
        downloadAgreementsError = t("couldn_t_load_the_terms", {
          error: formatApiError(e),
        });
      })
      .finally(() => {
        if (downloadTargetGame?.product_id === game.product_id) downloadAgreementsLoading = false;
      });
    try {
      downloadInstallPath = await api.getDefaultInstallPath(game.product_id);
    } catch {
      downloadInstallPath = `~/.local/share/dmmgp-native/games/${game.product_id}`;
    }
    downloadLaunchAfter = true;
    downloadCreateShortcut = true;
    downloadAddToMenu = true;
    showDownloadModal = true;
  }

  async function handleBrowseInstallDir() {
    try {
      const selected = await api.selectInstallDirectory(downloadInstallPath);
      if (selected) {
        downloadInstallPath = selected;
      }
    } catch (e) {
      console.error("Browse install dir failed:", e);
    }
  }

  async function executeDownload() {
    if (!downloadTargetGame) return;
    const game = downloadTargetGame;
    if (downloadAgreementsLoading) return;
    if (downloadAgreements.length > 0 && !downloadAgreementAccepted) return;
    if (downloadAgreementsError) {
      void showAppAlert(downloadAgreementsError);
      return;
    }
    showDownloadModal = false;

    // Install info answers rc 308 until the game's EULA is confirmed; the checkbox above is
    // the user's consent, so this only fires from an explicit download click.
    if (downloadAgreements.length > 0) {
      try {
        await api.confirmGameAgreement(game.product_id, game.game_type);
      } catch (e) {
        void showAppAlert(t("download_error", { error: formatApiError(e) }));
        return;
      }
    }

    await runDownload(
      {
        product_id: game.product_id,
        title: game.title,
        package_image_url: game.package_image_url,
      },
      {
        gameType: game.game_type,
        installPathOverride: downloadInstallPath.trim() ? downloadInstallPath.trim() : null,
        createShortcut: downloadCreateShortcut,
        addToMenu: downloadAddToMenu,
        launchAfter: downloadLaunchAfter,
      }
    );
  }

  /**
   * One install run's bookkeeping, shared by ダウンロード and 再試行. The dock rows come from the
   * backend's `download-*` events; this only reports the outcome of the invoke itself.
   */
  async function runDownload(
    game: { product_id: string; title: string; package_image_url?: string | null; image_url?: string | null },
    options: DownloadOptions
  ) {
    downloadTaskOptions[game.product_id] = options;
    const cover = game.package_image_url ?? game.image_url ?? "";
    if (cover) downloadCovers[game.product_id] = cover;
    try {
      setStatus(t("downloading", { title: game.title }));
      const installedVersion = await api.downloadGame({ productId: game.product_id, ...options });
      // `null` means the run was cancelled; the backend has already removed its partial files.
      if (!installedVersion) {
        setStatus(t("cancelled_the_download_of", { title: game.title }));
        return;
      }
      installedSet.add(game.product_id);
      // A free title joins マイゲーム during its first install; reload so it appears
      // in the library and the store stops offering the download button.
      if (!games.some((g) => g.product_id === game.product_id)) {
        await loadGames();
      }
      await refreshGameConfigs();
      // The backend remembers the folder used; reload so a later settings save keeps it.
      settings = await api.getSettings().catch(() => settings);
      setStatus(t("download_complete", { title: game.title }));
      // Portal notification so the user still learns about it from another window.
      void api
        .showDesktopNotification(
          `download-${game.product_id}`,
          t("download_complete", { title: game.title }),
          t("launch_it_from_my_games")
        )
        .catch(() => {});
    } catch (e) {
      // A failed run already left a dock row that names the reason; don't repeat it in an alert.
      if (downloadTasks.some((task) => task.product_id === game.product_id && task.failed)) return;
      void showAppAlert(t("download_error", { error: formatApiError(e) }));
      dismissStatusToast();
    }
  }

  async function restoreDownloadQueue() {
    if (
      !downloadQueueEventsReady ||
      downloadQueueReady ||
      downloadQueueRestoreInProgress ||
      !userSession.access_token
    ) {
      return;
    }

    downloadQueueRestoreInProgress = true;
    try {
      const pending = await api.loadDownloadQueue();
      for (const saved of pending) {
        downloadTaskOptions[saved.product_id] = {
          gameType: saved.game_type,
          installPathOverride: saved.install_path_override,
          createShortcut: saved.create_shortcut,
          addToMenu: saved.add_to_menu,
          launchAfter: false,
        };
        if (downloadTasks.some((task) => task.product_id === saved.product_id)) continue;
        downloadTasks.push({
          product_id: saved.product_id,
          title: saved.title,
          current_file: "",
          current_file_index: 0,
          total_files: 0,
          downloaded_bytes: 0,
          total_bytes: 0,
          percentage: 0,
          speed_mbps: 0,
          is_paused: false,
          is_finished: false,
          error: null,
          status: "downloading",
          queued: true,
        });
      }
      downloadQueueReady = true;
      if (pending.length === 0) return;

      setStatus(t("resuming_unfinished_download_s", { count: pending.length }), 8000);
      for (const saved of pending) {
        void runDownload(
          { product_id: saved.product_id, title: saved.title },
          {
            gameType: saved.game_type,
            installPathOverride: saved.install_path_override,
            createShortcut: saved.create_shortcut,
            addToMenu: saved.add_to_menu,
            // Never launch a game automatically as a side effect of restoring its install.
            launchAfter: false,
          }
        );
      }
    } catch (error) {
      // Leave the saved queue untouched so a transient read failure cannot erase recovery data.
      console.error("Could not load the download queue:", error);
      setStatus(t("could_not_load_download_queue"), 8000);
    } finally {
      downloadQueueRestoreInProgress = false;
    }
  }

  function clearTaskRemovalTimer(productId: string) {
    const pending = downloadRowTimers.get(productId);
    if (!pending) return;
    clearTimeout(pending);
    downloadRowTimers.delete(productId);
  }

  /** A finished row stays available for 起動 / フォルダを開く, then leaves on its own. */
  function scheduleTaskRemoval(productId: string, delayMs = 20000) {
    clearTaskRemovalTimer(productId);
    downloadRowTimers.set(
      productId,
      setTimeout(() => {
        downloadRowTimers.delete(productId);
        downloadTasks = downloadTasks.filter((task) => task.product_id !== productId);
      }, delayMs)
    );
  }

  /** Cover for the dock thumbnail: captured at start, else the library row for a resumed task. */
  function coverFor(productId: string): string | null {
    return downloadCovers[productId] ?? games.find((g) => g.product_id === productId)?.package_image_url ?? null;
  }

  /**
   * The compact dock appears on every page except マイゲーム. Its only navigation affordance is
   * this jump: expanding the full queue *over* the store hid the page the user was reading, so
   * the queue itself lives where it belongs, next to the library.
   */
  function openDownloadList() {
    selectTab("mygames");
    libraryFormat = "downloads";
    downloadDockExpanded = true;
    downloadQueueOpen = true;
  }

  /** 閉じる on a row that reached a terminal state. */
  function dismissTask(task: DownloadTask) {
    clearTaskRemovalTimer(task.product_id);
    downloadTasks = downloadTasks.filter((entry) => entry.product_id !== task.product_id);
  }

  /** 再試行 on a failed row: same options, and any `.dmm-part` files resume by Range. */
  async function retryTask(task: DownloadTask) {
    const options = downloadTaskOptions[task.product_id];
    const gameType =
      options?.gameType ??
      task.game_type ??
      games.find((game) => game.product_id === task.product_id)?.game_type;
    if (!gameType) return;
    const next: DownloadOptions = options ?? {
      gameType,
      installPathOverride: null,
      createShortcut: false,
      addToMenu: false,
      launchAfter: false,
    };
    dismissTask(task);
    await runDownload({ product_id: task.product_id, title: task.title }, next);
  }

  /** 起動 straight from a finished dock row. */
  async function launchFromTask(task: DownloadTask) {
    const gameType =
      games.find((entry) => entry.product_id === task.product_id)?.game_type ??
      task.game_type ??
      downloadTaskOptions[task.product_id]?.gameType;
    if (!gameType) return;
    await launchProduct(task.product_id, gameType);
  }

  function openFolderForTask(task: DownloadTask) {
    void api.openGameFolder(task.product_id).catch((e) => {
      void showAppAlert(t("couldn_t_open_the_folder", { error: formatApiError(e) }));
    });
  }

  async function launchProduct(productId: string, gameType: string) {
    try {
      setStatus(t("authenticating_launch"));
      const pid = await api.launchGame({
        productId,
        gameType,
        customWrapperOverride: gameWrapperOverride.trim() ? gameWrapperOverride.trim() : null,
      });
      setStatus(t("launched_pid", { pid }));
    } catch (e) {
      void showAppAlert(t("launch_error", { error: formatApiError(e) }));
      dismissStatusToast();
    }
  }

  async function triggerLaunch(game: GameItem) {
    await launchProduct(game.product_id, game.game_type);
  }

  async function installWinetricksVerb(verb: string) {
    winetricksStatus = t("installing", { name: verb });
    try {
      const output = await api.runWinetricksVerb(verb);
      winetricksStatus = t("done", { message: output.slice(0, 80) });
      // `dxvk` / `vkd3d` change what the prefix loads, so refresh the indicator.
      if (verb === "dxvk" || verb === "vkd3d") void loadD3dStatus();
    } catch (e) {
      winetricksStatus = t("error", { message: formatApiError(e) });
    }
  }

  async function installWebview2Runtime() {
    winetricksStatus = t("installing_the_webview2_runtime");
    try {
      const message = await api.installWebview2();
      winetricksStatus = t("done", { message: message.slice(0, 80) });
    } catch (e) {
      winetricksStatus = t("error", { message: formatApiError(e) });
    }
  }

  function formatBytes(bytes: number): string {
    if (!bytes || bytes <= 0) return "0 MB";
    const mb = bytes / (1024 * 1024);
    if (mb >= 1000) {
      return `${(mb / 1024).toFixed(2)} GB`;
    }
    return `${mb.toFixed(1)} MB`;
  }

  async function openGameProperties(game: GameItem) {
    editingGame = game;
    try {
      const cfg = await api.getGameConfig(game.product_id);
      // Carry the whole record so update bookkeeping survives a settings save.
      editingGameConfig = {
        ...cfg,
        product_id: cfg.product_id || game.product_id,
        extra_env: cfg.extra_env || {},
      };
    } catch {
      editingGameConfig = {
        product_id: game.product_id,
        install_path: null,
        runner_path: null,
        wine_prefix: null,
        custom_wrapper: null,
        extra_env: {},
        discrete_gpu: false,
      };
    }
    gameD3dStatus = null;
    gamePrefixStatus = "";
    gameVerifyResult = null;
    gameVerifyError = "";
    void loadGameD3dStatus(game.product_id);
    void loadGameShortcutState(game.product_id);
    showGamePropertiesModal = true;
  }

  async function saveGameProperties() {
    if (!editingGameConfig || !editingGame) return;
    try {
      await api.saveGameConfig(editingGameConfig);
      await refreshGameConfigs();
      const isInst = await api.checkGameInstalled(editingGame.product_id);
      if (isInst) {
        installedSet.add(editingGame.product_id);
      } else {
        installedSet.delete(editingGame.product_id);
      }
      showGamePropertiesModal = false;
      setStatus(t("saved_settings_for", { title: editingGame.title }));
    } catch (e) {
      void showAppAlert(t("couldn_t_save_settings", { error: formatApiError(e) }));
    }
  }

  function openActivationModal() {
    activationCode = "";
    activationConfirm = null;
    activationBusy = false;
    activationError = null;
    activationDone = false;
    showActivationModal = true;
  }

  async function confirmActivationCode() {
    const code = activationCode.trim();
    if (!code || activationBusy) return;
    activationBusy = true;
    activationError = null;
    try {
      activationConfirm = await api.confirmActivationCode(code);
    } catch (e) {
      activationError = formatApiError(e);
      activationConfirm = null;
    } finally {
      activationBusy = false;
    }
  }

  async function submitActivationCode() {
    if (!activationConfirm || activationBusy) return;
    activationBusy = true;
    activationError = null;
    try {
      await api.activateProduct(activationConfirm.activation_code);
      activationDone = true;
      activationConfirm = null;
      // The code adds the product to マイゲーム, so the library has to be re-read.
      await loadGames();
    } catch (e) {
      activationError = formatApiError(e);
    } finally {
      activationBusy = false;
    }
  }

  async function loadGameShortcutState(productId: string) {
    gameShortcutState = await api.getGameShortcutState(productId).catch(() => null);
  }

  /** Create (or overwrite) a shortcut from the settings flyout — a re-add, not a toggle. */
  async function addGameShortcut(target: "desktop" | "menu") {
    if (!editingGame || shortcutBusy) return;
    shortcutBusy = true;
    try {
      await api.createGameShortcut({
        productId: editingGame.product_id,
        title: editingGame.title,
        gameType: editingGame.game_type,
        toMenu: target === "menu",
        toDesktop: target === "desktop",
      });
      await loadGameShortcutState(editingGame.product_id);
      setStatus(
        target === "menu"
          ? t("added_to_the_application_menu")
          : t("desktop_shortcut_created"),
      );
    } catch (e) {
      void showAppAlert(t("could_not_create_the_shortcut", { error: formatApiError(e) }));
    } finally {
      shortcutBusy = false;
    }
  }

  async function handleBrowseGameInstallDir() {
    if (!editingGameConfig) return;
    try {
      const selected = await api.selectInstallDirectory(editingGameConfig.install_path || null);
      if (selected) {
        editingGameConfig.install_path = selected;
      }
    } catch (e) {
      console.error("Browse install dir error:", e);
    }
  }

  async function handleBrowseGameWinePrefix() {
    if (!editingGameConfig) return;
    try {
      const selected = await api.selectInstallDirectory(editingGameConfig.wine_prefix || null);
      if (selected) {
        editingGameConfig.wine_prefix = selected;
      }
    } catch (e) {
      console.error("Browse prefix dir error:", e);
    }
  }

  async function linkExistingInstall(game: GameItem) {
    try {
      const selected = await api.selectInstallDirectory(null);
      if (selected) {
        await api.linkExistingGameInstall(game.product_id, selected);
        installedSet.add(game.product_id);
        await refreshGameConfigs();
        setStatus(t("set_the_install_folder_for", { title: game.title, path: selected }));
      }
    } catch (e) {
      void showAppAlert(t("couldn_t_set_the_install", { error: formatApiError(e) }));
    }
  }

  async function handleBrowseDefaultInstallRoot() {
    try {
      const selected = await api.selectInstallDirectory(settings.default_install_root || null);
      if (selected) settings.default_install_root = selected;
    } catch (e) {
      console.error("Browse install root error:", e);
    }
  }

  async function refreshGameConfigs() {
    try {
      const configs = await api.getGameConfigs();
      const map: Record<string, GameCustomConfig> = {};
      for (const config of configs) map[config.product_id] = config;
      gameConfigMap = map;
    } catch (e) {
      console.error("Error loading game configs:", e);
    }
  }

  async function uninstallGame(game: GameItem) {
    const installPath = gameConfigMap[game.product_id]?.install_path;
    if (!installPath) {
      void showAppAlert(t("no_install_location_is_recorded"));
      return;
    }
    const agreed = await showAppConfirm(
      t("uninstall_n_nthis_deletes_the", { title: game.title, path: installPath })
    );
    if (!agreed) return;
    try {
      await api.uninstallGame(game.product_id);
      installedSet.delete(game.product_id);
      await refreshGameConfigs();
      setStatus(t("uninstalled", { title: game.title }));
    } catch (e) {
      void showAppAlert(t("uninstall_error", { error: formatApiError(e) }));
    }
  }

  async function openGameFolder(game: GameItem) {
    try {
      await api.openGameFolder(game.product_id);
    } catch (e) {
      void showAppAlert(t("couldn_t_open_the_folder", { error: formatApiError(e) }));
    }
  }

  /** 更新を確認 → if the API still advertises a newer version, run the verified update. */
  async function checkAndUpdateGame(game: GameItem) {
    setStatus(t("checking_for_updates", { title: game.title }), 0);
    try {
      const status = await api.checkGameUpdate(game.product_id);
      if (!status.has_update) {
        await loadUpdateInfos();
        setStatus(
          status.installed_version
            ? t("is_up_to_date_v", { title: game.title, version: status.installed_version })
            : t("is_on_the_latest_version", { title: game.title })
        );
        return;
      }
      setStatus(t("updating_to_v", { title: game.title, version: status.latest_version ?? "" }), 0);
      const installed = await api.updateGame(game.product_id, game.game_type || "GCL");
      if (!installed) {
        setStatus(t("cancelled_the_update_of", { title: game.title }));
        return;
      }
      installedSet.add(game.product_id);
      await refreshGameConfigs();
      await loadUpdateInfos();
      setStatus(t("updated_to_v", { title: game.title, version: installed }));
    } catch (e) {
      void showAppAlert(t("update_error", { error: formatApiError(e) }));
      dismissStatusToast();
    }
  }

  function openContextMenu(
    x: number,
    y: number,
    items: ContextMenuItem[],
    productId?: string,
  ) {
    contextMenu = { x, y, items, productId };
    void placeContextMenu();
  }

  /**
   * Opens the account menu anchored to the avatar chip: the anchor is measured from the chip
   * and painted with `position: fixed`, so the menu hangs from its trigger at any window size
   * instead of drifting or being clipped by the top bar.
   */
  function toggleUserMenu() {
    if (showUserDropdown) {
      showUserDropdown = false;
      return;
    }
    const rect = userMenuWrapEl?.getBoundingClientRect();
    if (rect) {
      userMenuAnchor = { top: rect.bottom + 6, right: Math.max(8, window.innerWidth - rect.right) };
    }
    contextMenu = null;
    showUserDropdown = true;
  }

  /**
   * Keeps the menu inside the window using its real size rather than an estimate: separator
   * heights, long labels and every item are measured after the DOM update, and the menu flips
   * above/left of the pointer when there is no room below/right. Positioning happens before the
   * first paint, so a menu opened near an edge never flashes clipped.
   */
  async function placeContextMenu(focusFirst = true, focusedLabel?: string) {
    await tick();
    const menu = contextMenuEl;
    const current = contextMenu;
    if (!current || !menu) return;

    const margin = 6;
    const { width, height } = menu.getBoundingClientRect();
    const left = current.x + width + margin > window.innerWidth
      ? current.x - width
      : current.x;
    const top = current.y + height + margin > window.innerHeight
      ? current.y - height
      : current.y;

    const maxLeft = Math.max(margin, window.innerWidth - width - margin);
    const maxTop = Math.max(margin, window.innerHeight - height - margin);
    contextMenu = {
      ...current,
      x: Math.min(Math.max(margin, left), maxLeft),
      y: Math.min(Math.max(margin, top), maxTop),
    };

    // The menu is a real menu: focus its first entry so arrows/Enter work immediately.
    if (focusFirst) {
      const buttons = Array.from(menu.querySelectorAll<HTMLButtonElement>("button:not(:disabled)"));
      const focusedButton = focusedLabel
        ? buttons.find((button) => button.querySelector(".ctx-label")?.textContent === focusedLabel)
        : undefined;
      (focusedButton ?? buttons[0])?.focus();
    }
  }

  /** Create the freedesktop entries for a game from its context menu. */
  async function createGameShortcuts(game: GameItem) {
    try {
      // The menu entry always works; the desktop copy only when the session has a
      // desktop folder, which the backend reports rather than guessing.
      const state = await api.getGameShortcutState(game.product_id);
      await api.createGameShortcut({
        productId: game.product_id,
        title: game.title,
        gameType: game.game_type,
        toMenu: true,
        toDesktop: Boolean(state.desktop_dir),
      });
      setStatus(t("shortcut_created"));
    } catch (e) {
      void showAppAlert(t("could_not_create_the_shortcut", { error: formatApiError(e) }));
    }
  }

  /** Pin a game to the top of マイゲーム (the official 上部に固定 toggle). */
  async function toggleGamePin(game: GameItem) {
    try {
      await api.setGameFavorite(game.product_id, game.game_type, !game.is_favorite);
      setStatus(t(game.is_favorite ? "game_unpinned" : "game_pinned"));
      await loadGames();
    } catch (e) {
      void showAppAlert(t("couldn_t_update_pin", { error: formatApiError(e) }));
    }
  }

  async function toggleBrowserGamePin(game: BrowserGame) {
    if (!game.game_type) {
      void showAppAlert(
        t("couldn_t_update_pin", { error: t("browser_game_type_unavailable") }),
      );
      return;
    }

    const isFavorite = !game.is_favorite;
    try {
      await api.setGameFavorite(game.product_id, game.game_type, isFavorite);
      browserGames = browserGames.map((entry) =>
        entry.product_id === game.product_id ? { ...entry, is_favorite: isFavorite } : entry,
      );
      setStatus(t(isFavorite ? "game_pinned" : "game_unpinned"));
    } catch (error) {
      void showAppAlert(t("couldn_t_update_pin", { error: formatApiError(error) }));
    }
  }

  /** Hide an owned title from マイゲーム without deleting it. */
  async function hideGameFromMyGames(game: GameItem) {
    if (!(await showAppConfirm(t("hide_in_my_games", { title: game.title })))) return;
    try {
      await api.setGameVisibility(game.product_id, game.game_type, false);
      setStatus(t("hidden_in_my_games"));
      await loadGames();
    } catch (e) {
      void showAppAlert(t("couldn_t_update_visibility", { error: formatApiError(e) }));
    }
  }

  /** Remove a title from マイゲーム — DMM keeps it restorable from 削除済みゲーム. */
  async function removeGameFromMyGames(game: GameItem) {
    if (!(await showAppConfirm(t("remove_from_my_games", { title: game.title })))) return;
    try {
      await api.removeGameFromMyGames(game.product_id, game.game_type);
      setStatus(t("removed_from_my_games"));
      await loadGames();
    } catch (e) {
      void showAppAlert(t("couldn_t_remove_from_my", { error: formatApiError(e) }));
    }
  }

  async function resendSerial(game: GameItem) {
    if (serialResending[game.product_id]) return;
    serialResending = { ...serialResending, [game.product_id]: true };
    try {
      await api.resendSerial(game.product_id, game.game_type);
      setStatus(t("serial_code_resend_requested"));
    } catch (e) {
      void showAppAlert(formatApiError(e));
    } finally {
      const remaining = { ...serialResending };
      delete remaining[game.product_id];
      serialResending = remaining;
    }
  }

  function showGameInfo(game: GameItem) {
    openInternalProduct(game.product_id, game.is_adult, game.title, game.package_image_url);
  }

  /** `/v5/detail/actions` per title, fetched when a card menu first opens. */
  let productActions = $state<Record<string, ProductActions>>({});
  let productActionRequests: Record<string, Promise<ProductActions | null>> = {};
  let serialResending = $state<Record<string, boolean>>({});

  async function ensureProductActions(game: GameItem): Promise<ProductActions | null> {
    const cached = productActions[game.product_id];
    if (cached) return cached;
    const pending = productActionRequests[game.product_id];
    if (pending) return pending;

    const request = Promise.resolve()
      .then(() => api.getProductExtras(game.product_id, game.is_adult))
      .then((extras) => {
        productActions = { ...productActions, [game.product_id]: extras.actions };
        return extras.actions;
      })
      .catch(() => null)
      .finally(() => {
        delete productActionRequests[game.product_id];
      });
    productActionRequests[game.product_id] = request;
    return request;
  }

  /** Show the menu immediately; title-specific entries are filtered in once their flags arrive. */
  function openGameContextMenu(game: GameItem, x: number, y: number) {
    const installed = installedSet.has(game.product_id);
    const actions = productActions[game.product_id];
    const actionsPending = !actions;
    openContextMenu(
      x,
      y,
      gameContextItems(game, actions, actionsPending),
      game.product_id,
    );

    if (!actionsPending) return;
    void ensureProductActions(game).then((resolvedActions) => {
      if (contextMenu?.productId !== game.product_id) return;
      const focusedLabel = contextMenuEl
        ?.querySelector<HTMLElement>("button:focus .ctx-label")
        ?.textContent;
      contextMenu = {
        ...contextMenu,
        items: gameContextItems(game, resolvedActions),
      };
      void placeContextMenu(Boolean(focusedLabel), focusedLabel);
    });
  }

  /** ファイルを検査: the verified update path also repairs truncated or corrupt files. */
  async function verifyGameFiles(game: GameItem) {
    if (
      !(await showAppConfirm(
        t("verify_and_re_download_any", {
          title: game.title,
        })
      ))
    )
      return;
    setStatus(t("checking_files_for", { title: game.title }), 0);
    try {
      const installed = await api.updateGame(game.product_id, game.game_type || "GCL");
      if (!installed) {
        setStatus(t("cancelled_the_file_check_for", { title: game.title }));
        return;
      }
      await refreshGameConfigs();
      await loadUpdateInfos();
      setStatus(t("checked_the_files_for", { title: game.title }));
    } catch (e) {
      void showAppAlert(t("file_check_failed", { error: formatApiError(e) }));
      dismissStatusToast();
    }
  }

  /** Compact playtime; `total_play_time` is seconds and is absent for browser titles. */
  function formatPlaytime(seconds: number): string {
    const total = Math.floor(seconds / 60);
    if (total < 60) return t("m", { minutes: total });
    return t("h_m", {
      hours: Math.floor(total / 60),
      minutes: total % 60,
    });
  }

  /**
   * Applies every pending update in order. The download queue is serialised anyway, so awaiting
   * each title keeps the dock truthful instead of racing several installs.
   */
  async function updateAllGames() {
    if (bulkUpdateRunning) return;
    // Snapshot first: `updateInfos` is reloaded at the end, so it must not shrink mid-loop.
    const targets = updateInfos
      .map((info) => games.find((game) => game.product_id === info.product_id))
      .filter((game): game is GameItem => !!game);
    if (targets.length === 0) return;
    if (!(await showAppConfirm(t("apply_updates_in_order", { count: targets.length })))) return;

    bulkUpdateRunning = true;
    bulkUpdateTotal = targets.length;
    bulkUpdateDone = 0;
    let failed = 0;
    for (const game of targets) {
      setStatus(
        t("updating", { done: bulkUpdateDone, total: bulkUpdateTotal }),
        0,
      );
      try {
        const status = await api.checkGameUpdate(game.product_id);
        if (status.has_update) {
          const installed = await api.updateGame(game.product_id, game.game_type || "GCL");
          if (installed) installedSet.add(game.product_id);
        }
      } catch (e) {
        failed += 1;
        console.error("Bulk update failed:", game.product_id, e);
      }
      bulkUpdateDone += 1;
    }

    bulkUpdateRunning = false;
    await refreshGameConfigs();
    await loadUpdateInfos();
    setStatus(
      failed > 0
        ? t("applied_updates_failed", {
            done: bulkUpdateDone,
            total: bulkUpdateTotal,
            failed,
          })
        : t("applied_updates", { count: bulkUpdateDone }),
    );
  }

  /** Menu entries follow the installed state first, then the title's own action flags. */
  function gameContextItems(
    game: GameItem,
    actions?: ProductActions | null,
    actionsPending = false,
  ): ContextMenuItem[] {
    const installed = installedSet.has(game.product_id);
    // The endpoint falls back to all-false when it cannot be reached; an all-false answer must
    // not empty the menu, so gating only applies once at least one flag is set.
    const flags =
      actions &&
      (actions.is_create_shortcut ||
        actions.is_file_check ||
        actions.is_uninstall ||
        actions.is_disp_installed_dir ||
        actions.is_resend_serial ||
        actions.is_module_install)
        ? actions
        : null;
    const items: ContextMenuItem[] = [
      {
        icon: "pin",
        label: game.is_favorite ? t("unpin_from_top") : t("pin_to_top"),
        action: () => void toggleGamePin(game),
      },
      { icon: "eye-off", label: t("hide_in_my_games_2"), action: () => void hideGameFromMyGames(game) },
      { icon: "info", label: t("game_info"), action: () => showGameInfo(game) },
      { separator: true, label: "" },
    ];

    if (!installed) {
      // Nothing below applies before the game is on disk.
      items.push({
        icon: "download",
        label: t("downloads"),
        action: () => void openDownloadModalForGame(game),
      });
      items.push({
        icon: "folder",
        label: t("choose_existing_install"),
        action: () => void linkExistingInstall(game),
      });
    } else {
      items.push({ icon: "play", label: t("play_2"), action: () => void triggerLaunch(game) });
      items.push({
        icon: "refresh",
        label: t("check_for_updates"),
        action: () => void checkAndUpdateGame(game),
      });
      if (flags?.is_file_check !== false) {
        items.push({
          icon: "check",
          label: t("verify_game_files"),
          disabled: actionsPending,
          action: () => void verifyGameFiles(game),
        });
      }
      items.push({
        icon: "settings",
        label: t("launch_settings"),
        action: () => void openGameProperties(game),
      });
      if (flags?.is_disp_installed_dir !== false) {
        items.push({
          icon: "folder",
          label: t("open_install_folder"),
          disabled: actionsPending,
          action: () => void openGameFolder(game),
        });
      }
      if (flags?.is_create_shortcut !== false) {
        items.push({
          icon: "external",
          label: t("create_shortcut"),
          disabled: actionsPending,
          action: () => void createGameShortcuts(game),
        });
      }
      if (flags?.is_uninstall !== false) {
        items.push({ separator: true, label: "" });
        items.push({
          icon: "trash",
          label: t("uninstall"),
          danger: true,
          disabled: actionsPending,
          action: () => void uninstallGame(game),
        });
      }
    }

    if (flags?.is_resend_serial) {
      items.push({
        icon: "external",
        label: t("resend_serial_code"),
        disabled: actionsPending,
        action: () => void resendSerial(game),
      });
    }
    if (installed && flags?.is_module_install) {
      items.push({
        icon: "info",
        label: t("external_modules_linux_unavailable"),
        action: () => void showAppAlert(t("external_modules_linux_unavailable_detail")),
      });
    }

    items.push({ separator: true, label: "" });
    items.push({
      icon: "block",
      label: t("remove_from_my_games_2"),
      danger: true,
      action: () => void removeGameFromMyGames(game),
    });
    return items;
  }

  function storeContextItems(item: HomeGameItem): ContextMenuItem[] {
    const access = gameAccess(item);
    const installed = installedSet.has(item.product_id);
    // Same handler the card's button uses, so the menu cannot drift from the CTA:
    // browser titles open their page, paid ones go to the basket, the rest download.
    const items: ContextMenuItem[] = [
      { icon: "info", label: t("view_details"), action: () => openDetail(item) },
      {
        icon: access === "browser" ? "external" : access === "paid" ? "cart" : "download",
        label: t(actionLabel(item, installed)),
        action: () => handleStoreAction(item),
      },
    ];
    // Browser titles expose a public detail page; install-only titles do not.
    if (item.link_url && /^https?:\/\//i.test(item.link_url)) {
      items.push({
        label: t("open_store_page"),
        action: () => void launchExternalUrl(item.link_url as string),
      });
    }
    return items;
  }

  /** Replaces the WebView's stock menu everywhere; the app supplies its own items. */
  function handleContextMenu(event: MouseEvent) {
    const target = event.target as HTMLElement | null;
    // Text fields keep WebKit's own menu: cut/copy/paste need the engine's clipboard
    // path, and `document.execCommand("paste")` is refused by the webview.
    if (target?.closest("input, textarea, [contenteditable='true']")) {
      contextMenu = null;
      return;
    }
    event.preventDefault();
    contextMenu = null;
    const ctxEl = target?.closest<HTMLElement>("[data-ctx]");
    const pid = ctxEl?.dataset.pid;

    if (ctxEl?.dataset.ctx === "game" && pid) {
      const game = games.find((g) => g.product_id === pid);
      if (game) {
        void openGameContextMenu(game, event.clientX, event.clientY);
        return;
      }
    }
    if (ctxEl?.dataset.ctx === "store" && pid) {
      const item = catalogItems.find((i) => i.product_id === pid);
      if (item) {
        openContextMenu(event.clientX, event.clientY, storeContextItems(item));
        return;
      }
    }
    openContextMenu(event.clientX, event.clientY, [
      { label: t("reload"), action: () => void handleReload() },
      { label: t("settings_2"), action: () => (showSettingsModal = true) },
      { label: t("my_page"), action: () => selectTab("mypage") },
    ]);
  }

  /** Remaining time from the live speed, as H:MM:SS (locale-neutral). */
  function etaLabel(task: DownloadTask): string {
    if (task.queued || task.is_paused || task.speed_mbps <= 0) return "";
    if (task.total_bytes <= task.downloaded_bytes) return "";
    const seconds = Math.round(
      (task.total_bytes - task.downloaded_bytes) / (task.speed_mbps * 1_000_000)
    );
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const rest = seconds % 60;
    if (hours > 0) {
      return `${hours}:${minutes.toString().padStart(2, "0")}:${rest.toString().padStart(2, "0")}`;
    }
    return `${minutes}:${rest.toString().padStart(2, "0")}`;
  }

  async function togglePauseTask(task: DownloadTask) {
    if (!task || task.queued) return;
    try {
      if (task.is_paused) {
        await api.resumeDownload(task.product_id);
        task.is_paused = false;
      } else {
        await api.pauseDownload(task.product_id);
        task.is_paused = true;
      }
    } catch (e) {
      console.error("Toggle pause error:", e);
    }
  }

  /** 優先 on a waiting row: the backend reorders its slot queue, and the list mirrors it. */
  async function prioritizeTask(task: DownloadTask) {
    if (!task.queued) return;
    try {
      await api.promoteDownload(task.product_id);
      downloadTasks = [task, ...downloadTasks.filter((entry) => entry !== task)];
    } catch (e) {
      console.error("Prioritise download error:", e);
    }
  }

  async function cancelTask(task: DownloadTask) {
    if (!task) return;
    if (
      await showAppConfirm(
        task.queued
          ? t("cancel_the_queued_download_of", { title: task.title })
          : t("cancel_the_download_of", { title: task.title })
      )
    ) {
      try {
        await api.cancelDownload(task.product_id);
        // A queued task never emits a progress event of its own until it starts.
        downloadTasks = downloadTasks.filter((entry) => entry.product_id !== task.product_id);
      } catch (e) {
        console.error("Cancel download error:", e);
      }
    }
  }

  let reloading = $state(false);

  /**
   * 再読み込み: re-fetch everything that feeds the current page, not just the store
   * shelves. Every surface keeps its own loader (and its own cache), so a reload has to
   * drive each one; otherwise My Games kept showing the same rank card, mission banner,
   * recommendations and browser list and the button looked like it did nothing.
   */
  async function handleReload() {
    if (reloading) return;
    reloading = true;
    try {
      const tasks: Promise<unknown>[] = [
        loadStoreContent(),
        loadRecommendGames(),
        loadNewItems(),
        loadGenericBanners(),
        loadPrerelease(),
        loadUserRank(),
        loadMissionProgressions(),
        loadNotifications(),
      ];
      if (activeTab !== "mission") tasks.push(loadMissionHeadline());
      if (userSession.access_token) {
        tasks.push(loadGames(), loadBrowserGames());
      }
      if (activeTab === "gamelist") {
        tasks.push(searchCatalog(1, { force: true }));
      } else if (activeTab === "subscription") {
        tasks.push(loadSubscriptionContent());
      } else if (activeTab === "mission") {
        tasks.push(loadMissionContent());
      }
      await Promise.all(tasks);
      setStatus(t("reloaded"));
    } catch (e) {
      setStatus(formatApiError(e));
    } finally {
      reloading = false;
    }
  }
</script>

<svelte:head>
  <title>
    {activeTab === "store"
      ? (isAdultMode ? t("store_fanza_games") : t("store_dmm_games"))
      : activeTab === "mygames"
      ? t("my_games")
      : activeTab === "gamelist"
      ? (isAdultMode ? t("store_search_fanza_games") : t("store_search_dmm_games"))
      : activeTab === "subscription"
      ? (isAdultMode ? t("store_subscription_fanza_games") : t("store_subscription_dmm_games"))
      : activeTab === "mission"
      ? t("mission_list")
      : "DMM GAMES"}
  </title>
</svelte:head>

<svelte:window
  onclick={(event) => {
    contextMenu = null;
    // A dropdown behaves like a menu: a click outside its trigger or itself closes it.
    if (showUserDropdown && !(event.target as Element | null)?.closest(".topbar-user-wrap")) {
      showUserDropdown = false;
    }
  }}
  oncontextmenu={handleContextMenu}
  onscrollcapture={(event) => {
    // Scrolling a menu itself (a long menu on a short window) must not dismiss it; its anchor
    // would still be valid, while scrolling the page moves the trigger away.
    const insideMenu =
      event.target instanceof Element &&
      Boolean(
        event.target.closest(".app-context-menu") ?? event.target.closest(".dmm-popover-menu")
      );
    if (insideMenu) return;
    contextMenu = null;
    showUserDropdown = false;
  }}
  onresize={() => {
    contextMenu = null;
    showUserDropdown = false;
  }}
  onkeydown={(e) => {
    if (e.key === "Escape") {
      if (contextMenu) {
        contextMenu = null;
        return;
      }
      if (showUserDropdown) {
        showUserDropdown = false;
        return;
      }
      // Escape closes the front-most dialog — the same order the backdrops are stacked in.
      // The FANZA gate and the first-run wizard need an explicit answer, so they swallow
      // Escape instead of closing and revealing the dialog underneath.
      switch (topModalId()) {
        case "download":
          showDownloadModal = false;
          return;
        case "properties":
          showGamePropertiesModal = false;
          return;
        case "settings":
          showSettingsModal = false;
          return;
        case "detail":
          showDetailGame = null;
          return;
        case "purchaseDisabled":
          purchaseModalContext = null;
          return;
        case "coupons":
          showCouponModal = false;
          return;
        case "notifications":
          showNotificationsModal = false;
          return;
        case "mission":
          showMissionModal = false;
          return;
        case "activation":
          showActivationModal = false;
          return;
        case "login":
          showLoginModal = false;
          return;
        case "missionDetail":
          closeMissionDetail();
          return;
        case "launchNotice":
          void closeLaunchNotice();
          return;
        case "fanza":
        case "onboarding":
          return;
        default:
          return;
      }
    }
    // Tab stays inside the front-most dialog instead of walking into the page behind it.
    if (e.key === "Tab" && topModalId()) {
      const layer = frontDialogElement();
      if (!layer) return;
      const items = Array.from(layer.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR)).filter(
        (el) => el.offsetParent !== null || el === document.activeElement
      );
      if (items.length === 0) return;
      const first = items[0];
      const last = items[items.length - 1];
      const active = document.activeElement;
      if (e.shiftKey && (active === first || !layer.contains(active))) {
        e.preventDefault();
        last.focus();
      } else if (!e.shiftKey && (active === last || !layer.contains(active))) {
        e.preventDefault();
        first.focus();
      }
    }

    if (!contextMenu || (e.key !== "ArrowDown" && e.key !== "ArrowUp")) return;
    const entries = Array.from(
      document.querySelectorAll<HTMLElement>(".app-context-menu button:not(:disabled)")
    );
    if (entries.length === 0) return;
    e.preventDefault();
    const current = entries.indexOf(document.activeElement as HTMLElement);
    const next =
      e.key === "ArrowDown"
        ? (current + 1) % entries.length
        : (current - 1 + entries.length) % entries.length;
    entries[next].focus();
  }}
/>

<div
  class="app-root"
  class:fanza-mode={isAdultMode}
  data-modal-open={topModalId() !== null}
  style="--download-dock-h: {downloadTasks.length > 0 ? downloadDockHeight : 0}px"
>
  <AppContextMenu
    menu={contextMenu}
    bind:element={contextMenuEl}
    onClose={() => (contextMenu = null)}
  />

  <HeaderBar
    {activeTab}
    {reloading}
    {showNotificationsModal}
    {unreadNotifications}
    {userSession}
    {userRank}
    {showUserDropdown}
    {userMenuAnchor}
    bind:userMenuWrapEl
    {isAdultMode}
    {versionSuccessMsg}
    onReload={handleReload}
    onSelectTab={selectTab}
    onOpenNotifications={openNotifications}
    onOpenCoupons={() => (showCouponModal = true)}
    onRefreshUserInfo={() => void api.refreshUserInfo().then((s) => (userSession = s))}
    onShowPurchaseDisabled={() => showPurchaseDisabledModal()}
    onOpenExternalUrl={(url) => void openExternalUrl(url)}
    onToggleUserMenu={toggleUserMenu}
    onCloseUserDropdown={() => (showUserDropdown = false)}
    onOpenSettings={() => (showSettingsModal = true)}
    onOpenAbout={() => {
      showUserDropdown = false;
      showAboutModal = true;
    }}
    onLogout={handleLogout}
    onOpenLogin={openLoginDialog}
    onSetAdultMode={setAdultMode}
    onRequestAdultMode={() => requestAdultMode("current")}
    {supportUrl}
  />

  <!-- Main Content Area (Light #F4F5F7) -->
  <div class="dmm-app-canvas">
    {#if isAdultMode && fanzaBlocked}
      <div class="fanza-blocked-banner">
        {t("fanza_games_content_isn_t_2")}
      </div>
    {/if}
    <!--
      Switching 表示サービス rebuilds the active view: the old service's rows are gone from
      the first frame, and the new page fades in instead of swapping instantly.
    -->
    {#key isAdultMode}
    <div class="service-view" in:fade={{ duration: 180 }}>
    <!-- VIEW 1: STORE TOP (ストアトップ - 1:1 with Wine Screenshot 6) -->
    {#if activeTab === "store"}
      <StoreView
        bind:userSession
        bind:searchQuery
        bind:activeHeroIndex
        bind:heroVideoEl
        bind:heroMediaReady
        bind:newReleaseStart
        {games}
        {recentGames}
        {userRank}
        {genericBanners}
        {isAdultMode}
        {staleNotice}
        {storeBanners}
        {heroVolume}
        {heroMuted}
        {newReleases}
        {prerelease}
        {preRegistrationBusyId}
        {recommendGames}
        {newItems}
        {newItemsFloor}
        {freePopularRanking}
        {freeStartRanking}
        {premiumRanking}
        {premiumRecent}
        onSelectTab={(tab) => selectTab(tab)}
        onOpenNotifications={openNotifications}
        onOpenExternalUrl={(url) => void openExternalUrl(url)}
        onShowPurchaseDisabled={() => showPurchaseDisabledModal()}
        onOpenInternalProduct={openInternalProduct}
        onReload={() => handleReload()}
        onSearchCatalog={(keyword) => {
          activeTab = "gamelist";
          applyCatalogQuery({ keyword });
        }}
        onStopHeroTimer={stopHeroTimer}
        onStartHeroTimer={startHeroTimer}
        onPrevHero={prevHero}
        onNextHero={nextHero}
        onToggleHeroMute={toggleHeroMute}
        onSetHeroVolume={setHeroVolume}
        onHandleBannerNavigation={handleBannerNavigation}
        onOpenDetail={openDetail}
        onOpenDmmLink={openDmmLink}
        onPreRegisterGame={(item) => void preRegisterGame(item)}
        onLoadNewItems={(floor) => void loadNewItems(floor)}
        onOpenPremiumCatalog={() => openPremiumCatalog()}
      />

    <!-- VIEW 2: MY GAMES (マイゲーム - 1:1 with Wine Screenshot 7) -->
    {:else if activeTab === "mygames"}
      <LibraryView
        bind:libraryFloor
        bind:libraryFormat
        bind:libraryInstallState
        bind:librarySort
        bind:filterUpdateOnly
        bind:filterFavoriteOnly
        bind:searchQuery
        {libraryCounts}
        {filteredGames}
        {browserGames}
        onToggleBrowserGamePin={(game) => void toggleBrowserGamePin(game)}
        {installedSet}
        {updateSet}
        {updateInfos}
        {bulkUpdateRunning}
        {bulkUpdateDone}
        {bulkUpdateTotal}
        {gameConfigMap}
        {userRank}
        {genericBanners}
        {missionHeadline}
        {myGameRecommendationItems}
        onOpenActivationModal={openActivationModal}
        onSelectTab={(tab) => selectTab(tab)}
        onOpenExternalUrl={(url) => void openExternalUrl(url)}
        onUpdateAllGames={() => void updateAllGames()}
        onLaunchBrowserGame={(bg) => void launchBrowserLibraryGame(bg)}
        onTriggerLaunch={(game) => void triggerLaunch(game)}
        onOpenDownloadModal={(game) => void openDownloadModalForGame(game)}
        onOpenContextMenu={(game, x, y) => void openGameContextMenu(game, x, y)}
        onOpenDetail={openDetail}
        {formatPlaytime}
      />

    <!-- VIEW 3: GAMES LIST (ゲーム一覧 - Internal in-app catalog) -->
    {:else if activeTab === "mypage"}
      <div class="mypage-shell">
        <MyPageView session={userSession} isAdult={isAdultMode} onOpenExternal={openExternalUrl} />
      </div>

    {:else if activeTab === "gamelist"}
      <CatalogView
        items={catalogVisible}
        total={catalogTotal}
        page={catalogPage}
        pageCount={catalogPageCount}
        loading={catalogLoading}
        keyword={catalogKeyword}
        floor={catalogFloor}
        sort={catalogSort}
        pageTitle={catalogPageTitle}
        genre={catalogGenre}
        maker={catalogMaker}
        playType={catalogPlayType}
        os={catalogOs}
        genreFacets={catalogGenreFacets}
        makerFacets={catalogMakerFacets}
        onSearch={applyCatalogQuery}
        onPage={(page) => void searchCatalog(page)}
        onDetail={openDetail}
        onFilter={applyCatalogFilter}
        installedIds={installedSet}
        onAction={handleStoreAction}
        onManageExternal={(f) =>
          void launchExternalUrl(
            f === "premium" ? subscriptionUrl(isAdultMode) : `${storeHost(isAdultMode)}/`
          )}
      />

    <!-- VIEW 4: SUBSCRIPTION (遊び放題 - 1:1 with Wine Screenshot 4) -->
    {:else if activeTab === "subscription"}
      <SubscriptionView
        banners={subscriptionBanners}
        picks={subscriptionPicks}
        recent={subscriptionRecent}
        ranking={subscriptionRanking}
        loading={subscriptionLoading}
        error={subscriptionError}
        isAdult={isAdultMode}
        onSearch={(keyword) => openPremiumCatalog(keyword)}
        onOpenBanner={openSubscriptionBanner}
        onOpenProduct={openDetail}
        onSeeAll={() => openPremiumCatalog()}
        onManageSubscription={() => void launchExternalUrl(subscriptionUrl(isAdultMode))}
      />

    <!-- VIEW 5: MISSION (ミッション一覧 - 1:1 with Wine Screenshot 2) -->
    {:else if activeTab === "mission"}
      <MissionPage
        missionData={missionData}
        missionHeadline={missionHeadline}
        {missionTerms}
        {missionTermsError}
        detailPanel={missionDetailPanel}
        detailPanelOpen={missionDetailPanelOpen}
        detailPanelLoading={missionDetailPanelLoading}
        detailPanelError={missionDetailPanelError}
        isAdultMode={isAdultMode}
        bind:missionFilter
        setAdultMode={setAdultMode}
        profileRegistered={userSession.is_profile_registered ?? false}
        profileRegistrationUrl={missionProfileRegistrationUrl()}
        openMissionDetail={openMissionDetail}
        openStepDetail={openMissionStepDetail}
        onChallenge={(step) => void challengeMission(step)}
        onClaim={(step) => void claimMissionReward(step)}
        onBackFromDetail={closeMissionDetailPanel}
        challenging={missionChallenging}
        claiming={missionClaiming}
        openMissionLink={openDmmLink}
        openExternalUrl={openExternalUrl}
        missionUrl={missionUrl}
        supportUrl={supportUrl}
        canClaimAll={Boolean(
          missionData &&
            [...missionData.limited, ...missionData.daily, ...missionData.weekly, ...missionData.monthly]
              .some((mission) => mission.status === "achieved")
        )}
        claimingAll={missionClaimAll}
        onClaimAll={claimAllMissionRewards}
        onClaimDetailRewards={claimMissionPanelRewards}
      />
    {/if}
    </div>
    {/key}
  </div>

  <DownloadDock
    {downloadTasks}
    bind:downloadDockExpanded
    bind:downloadDockHeight
    bind:downloadQueueOpen
    {activeTab}
    {coverFor}
    {formatBytes}
    {etaLabel}
    onRetryTask={(task) => void retryTask(task)}
    onLaunchFromTask={(task) => void launchFromTask(task)}
    onOpenFolderForTask={openFolderForTask}
    onPrioritizeTask={(task) => void prioritizeTask(task)}
    onTogglePauseTask={(task) => void togglePauseTask(task)}
    onDismissTask={dismissTask}
    onCancelTask={(task) => void cancelTask(task)}
    onOpenDownloadList={openDownloadList}
  />

  {#if appDialogRequest}
    <AppDialogModal
      request={appDialogRequest}
      bind:dialogElement={appDialogElement}
      onClose={closeAppDialog}
    />
  {/if}

  {#if showAboutModal}
    <AboutModal
      {dmmClientVersion}
      onClose={() => (showAboutModal = false)}
      onOpenExternalUrl={(url) => void launchExternalUrl(url)}
    />
  {/if}

  <!-- MODAL: Per-Game Launch Options / Properties (Steam / Bottles Style) -->
  {#if showGamePropertiesModal && editingGame && editingGameConfig}
    <GamePropertiesModal
      game={editingGame}
      bind:config={editingGameConfig}
      {settings}
      {runners}
      {gameD3dStatus}
      bind:gamePrefixBusy
      bind:gamePrefixStatus
      {gameVerifyBusy}
      {gameVerifyResult}
      {gameVerifyError}
      {shortcutBusy}
      {gameShortcutState}
      onClose={() => (showGamePropertiesModal = false)}
      onSave={saveGameProperties}
      onBrowseInstallDir={handleBrowseGameInstallDir}
      onVerifyFiles={() => void verifyEditingGameFiles()}
      onRepairRedownload={() => {
        if (editingGame) {
          showGamePropertiesModal = false;
          void openDownloadModalForGame(editingGame);
        }
      }}
      onOpenWinetricksGui={() => editingGame && openWinetricksGui(editingGame.product_id)}
      onInstallWinetricksVerb={(verb) => void installGameWinetricksVerb(verb)}
      onResetPrefix={() => editingGame && void resetWinePrefix(editingGame.product_id)}
      onBackupSavedata={() => void backupGameSavedata()}
      onCreateDedicatedPrefix={() => void createDedicatedGamePrefix()}
      onAddShortcut={(target) => void addGameShortcut(target)}
      onBrowseWinePrefix={handleBrowseGameWinePrefix}
      onToggleEnvPreset={toggleEnvPreset}
    />
  {/if}

  <LaunchStatusToast message={launchStatus} onDismiss={dismissStatusToast} />

  {#if documentAgreementPrompt || documentAgreementCheckError}
    <DocumentAgreementModal
      zIndex={modalZ("documentAgreement")}
      prompt={documentAgreementPrompt}
      checkError={documentAgreementCheckError}
      submitError={documentAgreementSubmitError}
      checking={documentAgreementChecking}
      submitting={documentAgreementSubmitting}
      bind:accepted={documentAgreementAccepted}
      onAccept={() => void submitDocumentAgreement()}
      onRetry={() => void checkDocumentAgreement()}
      onContinue={() => (documentAgreementCheckError = null)}
    />
  {/if}

  <!-- MODAL: Official Download Modal (Wine Screenshot 8) -->
  {#if showDownloadModal && downloadTargetGame}
    <DownloadModal
      zIndex={modalZ("download")}
      game={downloadTargetGame}
      bind:installPath={downloadInstallPath}
      needsClaim={downloadNeedsClaim}
      agreementsLoading={downloadAgreementsLoading}
      agreementsError={downloadAgreementsError}
      agreements={downloadAgreements}
      bind:agreementsOpen={downloadAgreementsOpen}
      bind:agreementAccepted={downloadAgreementAccepted}
      bind:launchAfter={downloadLaunchAfter}
      bind:createShortcut={downloadCreateShortcut}
      bind:addToMenu={downloadAddToMenu}
      onClose={() => (showDownloadModal = false)}
      onBrowseInstallDir={handleBrowseInstallDir}
      onExecuteDownload={executeDownload}
    />
  {/if}

  <!-- MODAL: In-App Missions Modal -->
  {#if showMissionModal}
    <MissionModal
      zIndex={modalZ("mission")}
      progressions={missionProgressions}
      profileRegistered={userSession.is_profile_registered ?? false}
      profileRegistrationUrl={missionProfileRegistrationUrl()}
      medalExchangeUrl={missionUrl("/medal/")}
      medalPassbookUrl={missionUrl("/medal/history/")}
      onClose={() => (showMissionModal = false)}
      onOpenExternalUrl={openExternalUrl}
      onClaimAll={claimAllMissionRewards}
      claimingAll={missionClaimAll}
      canClaimAll={Boolean(
        missionData &&
          [...missionData.limited, ...missionData.daily, ...missionData.weekly, ...missionData.monthly]
            .some((mission) => mission.status === "achieved")
      )}
    />
  {/if}

  <!-- MODAL: ミッション詳細 (/v5/mission/catalog, 受取 = /v5/mission/catalog/award) -->
  {#if missionDetail || missionDetailLoading || missionDetailError}
    <MissionDetailModal
      {missionDetail}
      loading={missionDetailLoading}
      error={missionDetailError}
      challenging={missionChallenging}
      claiming={missionClaiming}
      rewardLabel={missionDetail ? missionRewardLabel(missionDetail) : ""}
      onClose={closeMissionDetail}
      onChallenge={(step) => void challengeMission(step)}
      onClaim={(step) => void claimMissionReward(step)}
      onClaimCurrent={() => void claimCurrentMissionReward()}
      onOpenDetails={openMissionStepDetail}
      onOpenLink={(url) => void openDmmLink(url)}
    />
  {/if}

  <!-- MODAL: アクティベーションコード (live /v5/activate/confirm → /v5/activate) -->
  {#if showActivationModal}
    <ActivationModal
      zIndex={modalZ("activation")}
      bind:activationCode
      {activationConfirm}
      {activationBusy}
      {activationError}
      {activationDone}
      onClose={() => (showActivationModal = false)}
      onBack={() => (activationConfirm = null)}
      onConfirm={confirmActivationCode}
      onSubmit={submitActivationCode}
    />
  {/if}

  <!-- MODAL: Coupons (live /v5/coupon/appeals) -->
  {#if showCouponModal}
    <CouponView
      isAdult={isAdultMode}
      onClose={() => (showCouponModal = false)}
      onOpenExternal={openExternalUrl}
    />
  {/if}

  <!-- MODAL: 通知 (live /getLogNotification feed, opened by the bell and the news links) -->
  {#if showNotificationsModal}
    <NotificationModal
      items={notificationItems}
      loading={notificationLoading}
      error={notificationError}
      onClose={() => (showNotificationsModal = false)}
      onReload={() => void loadNotifications()}
      onRead={(id) => void markNotificationRead(id)}
      onReadAll={markAllNotificationsRead}
      onOpenLink={(link, title, image) => openDmmLink(link, title, image)}
    />
  {/if}

  {#if purchaseModalContext}
    <div
      class="dmm-modal-backdrop"
      use:modalLayer={"purchaseDisabled"}
      style="z-index: {modalZ('purchaseDisabled')}"
    >
      <div
        class="dmm-download-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="purchase-disabled-title"
        style="width: min(460px, 92vw)"
      >
        <div class="dialog-header">
          <span class="dialog-title" id="purchase-disabled-title">{t("purchase_disabled_title")}</span>
          <Button variant="icon" onclick={() => (purchaseModalContext = null)}>
            <Icon name="close" label={t("close")} />
          </Button>
        </div>
        <div class="dialog-body">
          {#if purchaseModalContext.title}
            <p class="download-target-prompt">
              <strong>{t("purchase_disabled_item", { title: purchaseModalContext.title })}</strong>
            </p>
          {/if}
          <div class="notices-box">
            <p>{t("purchase_disabled_body")}</p>
          </div>
          <Button
            variant="primary"
            fullWidth
            onclick={() => {
              const adult = !!purchaseModalContext?.isAdult;
              purchaseModalContext = null;
              void launchExternalUrl(`${storeHost(adult)}/`);
            }}
          >
            {t("open_dmm_store_site")}
          </Button>
        </div>
        <div class="dialog-footer">
          <Button variant="secondary" onclick={() => (purchaseModalContext = null)}>
            {t("close")}
          </Button>
          {#if purchaseModalContext.url || purchaseModalContext.urlPromise}
            <Button
              variant="secondary"
              onclick={async () => {
                const ctx = purchaseModalContext;
                purchaseModalContext = null;
                const target = ctx?.urlPromise ? await ctx.urlPromise : ctx?.url;
                if (target) void launchExternalUrl(target);
              }}
            >
              {t("open_product_page")}
            </Button>
          {/if}
        </div>
      </div>
    </div>
  {/if}

  <!-- MODAL: Product detail -->
  {#if showDetailGame}
    <DetailModal
      item={showDetailGame}
      updateVersion={detailUpdateVersion(showDetailGame)}
      installed={showDetailGame ? installedSet.has(showDetailGame.product_id) : false}
      onClose={() => (showDetailGame = null)}
      onDownload={(item) => {
        showDetailGame = null;
        openDownloadModalForGame(homeToGameItem(item));
      }}
      onPlay={(item) => {
        const target = games.find((g) => g.product_id === item.product_id);
        showDetailGame = null;
        if (target) triggerLaunch(target);
      }}
      onOpenStore={(_item, url) => {
        void launchExternalUrl(url);
      }}
      onOpenImage={(url) => openDmmLink(url)}
      onSelectProduct={(item) => openDetail(item)}
      onAction={(item) => handleStoreAction(item)}
      onPurchase={(item) => openExternalPurchase(item)}
    />
  {/if}

  <!-- MODAL: Program Settings Modal (アプリ全体の設定) -->
  {#if showSettingsModal}
    <SettingsModal
      bind:settings
      {settingsTab}
      onSelectTab={openSettingsTab}
      onClose={() => (showSettingsModal = false)}
      onSave={saveAppSettings}
      onOpenOnboarding={() => {
        showSettingsModal = false;
        showOnboarding = true;
      }}
      {runners}
      {umuStatus}
      {d3dStatus}
      {winetricksStatus}
      {diagnostics}
      onLoadDiagnostics={() => void loadDiagnostics()}
      onClearShelfCache={() => void clearShelfCache()}
      {userSession}
      {storeServicePreferenceSaving}
      {serviceRadioVersion}
      onUpdateStoreStartPreference={(adult) => void updateStoreStartPreference(adult)}
      onRequestAdultMode={(source) => requestAdultMode(source)}
      {startupPages}
      {notificationConfig}
      {notificationConfigLoading}
      {notificationConfigError}
      onLoadNotificationConfig={() => void loadNotificationConfig()}
      onAllowAllNotifications={() => void allowAllNotificationGenres()}
      onUpdateNotificationPreference={(item, value) => void updateNotificationPreference(item, value)}
      {hardware}
      {refreshingDevices}
      {hardwareError}
      {deviceAuthBusy}
      {deviceAuthError}
      bind:deviceName
      bind:deviceAuthCode
      onLoadDevices={loadDevices}
      onRemoveDevice={(device) => void removeAuthorizedDevice(device)}
      onSendDeviceAuthCode={() => void sendDeviceAuthCode()}
      onRegisterDevice={() => void registerCurrentDevice()}
      onSetDeviceAuthAll={(enabled) => void setDeviceAuthenticationAll(enabled)}
      onSetAccountPlayerPreference={(preference, enabled) =>
        void setAccountPlayerPreference(preference, enabled)}
      onOpenExternalUrl={(url) => void openExternalUrl(url)}
      onBrowseGlobalWinePrefix={handleBrowseGlobalWinePrefix}
      onBrowseDefaultInstallRoot={handleBrowseDefaultInstallRoot}
      onOpenWinetricksGui={() => openWinetricksGui()}
      onInstallWinetricksVerb={(verb) => installWinetricksVerb(verb)}
      onInstallWebview2={() => installWebview2Runtime()}
      onResetPrefix={() => void resetWinePrefix()}
      onToggleEnvPreset={toggleEnvPreset}
    />
  {/if}

  <!-- MODAL: OAuth Login Modal -->
  {#if showLoginModal}
    <LoginModal
      zIndex={modalZ("login")}
      {loginUrl}
      bind:authCodeInput
      {loginError}
      {authenticating}
      onClose={() => (showLoginModal = false)}
      onOpenExternalUrl={(url) => void openInAppLogin(url)}
      onSubmitAuthCode={submitAuthCode}
    />
  {/if}

  <!-- MODAL: FANZA GAMES switch warning, styled after the official FANZA age gate -->
  {#if fanzaWarningOpen}
    <FanzaWarningModal
      bind:dontAskAgain={fanzaDontAskAgain}
      onConfirm={confirmAdultMode}
      onCancel={cancelAdultMode}
    />
  {/if}

  <!-- MODAL: startup お知らせ (official client opens this for the LAUNCH_POPUP banner) -->
  {#if launchNotice}
    <LaunchNoticeModal
      notice={launchNotice}
      onClose={closeLaunchNotice}
      onFollow={followLaunchNotice}
    />
  {/if}

  <!-- MODAL: First-launch setup -->
  {#if showOnboarding}
    <OnboardingWizard
      bind:settings
      {runners}
      adult={isAdultMode}
      loggedIn={Boolean(userSession.access_token)}
      accountName={userSession.nickname ?? userSession.email ?? userSession.user_id ?? ""}
      {loginError}
      onServiceChange={selectOnboardingService}
      onLogin={startOnboardingLogin}
      onSubmitLogin={completeLogin}
      onBrowseInstallRoot={handleBrowseDefaultInstallRoot}
      onFinish={finishOnboarding}
      onSkip={skipOnboarding}
    />
  {/if}
  {#if maintenanceVisible}
    <MaintenanceOverlay
      title={t("maintenance_page_title")}
      message={t("dmm_service_is_under_maintenance")}
      retryLabel={t("retry")}
      onRetry={() => window.location.reload()}
      onOpenExternal={(url) => void launchExternalUrl(url)}
    />
  {/if}
</div>

<style>
  .app-root {
    display: flex;
    flex-direction: column;
    height: 100vh;
    width: 100vw;
    overflow: hidden;
    font-family: var(--dmm-font-sans);
    color: var(--dmm-text-main);
    background-color: var(--dmm-canvas-bg);
    user-select: none;
  }

  /* 2. CANVAS MAIN VIEWPORT */
  .dmm-app-canvas {
    flex: 1;
    overflow: hidden;
    position: relative;
    background-color: var(--dmm-canvas-bg);
  }

  /* Holds the active page so a service switch can cross-fade the whole surface. */
  .service-view {
    height: 100%;
  }

  /* マイページ had no scroller of its own and was clipped by the canvas. */
  .mypage-shell {
    height: 100%;
    overflow-y: auto;
    box-sizing: border-box;
  }

  /* MODALS */
  /* A dialog owns the page: the viewports behind it do not scroll while one is open. */
  .app-root[data-modal-open="true"] :global(.store-showcase-viewport),
  .app-root[data-modal-open="true"] :global(.mygames-main-viewport),
  .app-root[data-modal-open="true"] :global(.catalog),
  .app-root[data-modal-open="true"] :global(.sub-view) {
    overflow-y: hidden;
  }

  .fanza-blocked-banner {
    margin: 12px 24px 0;
    padding: 10px 14px;
    background: var(--dmm-warn-bg);
    border: 1px solid var(--dmm-warn-border);
    border-radius: 4px;
    font-size: 12px;
    color: var(--dmm-warn-text);
  }


  </style>
