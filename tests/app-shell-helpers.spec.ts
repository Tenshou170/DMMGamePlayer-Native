import { expect, test } from "@playwright/test";
import { catalogCacheKey, catalogOsParam, filterCatalogItems } from "../src/lib/app-shell/catalog";
import {
  gameContextItems,
  storeContextItems,
  type GameContextActions,
} from "../src/lib/app-shell/context-menu";
import { etaLabel, formatBytes, type DownloadTask } from "../src/lib/app-shell/download";
import { buildProductSearchFallbackUrl } from "../src/lib/app-shell/links";
import {
  hasClaimableMission,
  missionProfileRegistrationUrl,
  missionRewardLabel,
  missionRewardStatus,
  missionUrl,
  supportUrl,
} from "../src/lib/app-shell/mission";
import {
  HERO_AUDIO_STORAGE_KEY,
  migrateLegacyRecentlyChecked,
  parseRecentlyCheckedMap,
  parseStoredHeroAudio,
  recentlyCheckedScope,
  RECENTLY_CHECKED_STORAGE_KEY,
} from "../src/lib/app-shell/ui-state";
import type { GameItem, HomeGameItem, MissionCatalogData, ProductActions } from "../src/lib/types";

const t = (key: string, vars?: Record<string, string | number>) =>
  vars ? `${key}:${Object.values(vars).join(",")}` : key;

class FakeStorage {
  private map = new Map<string, string>();
  get length() {
    return this.map.size;
  }
  key(index: number) {
    return [...this.map.keys()][index] ?? null;
  }
  getItem(key: string) {
    return this.map.get(key) ?? null;
  }
  setItem(key: string, value: string) {
    this.map.set(key, value);
  }
  removeItem(key: string) {
    this.map.delete(key);
  }
}

function homeItem(overrides: Partial<HomeGameItem> = {}): HomeGameItem {
  return {
    product_id: "p1",
    title: "Title",
    image_url: null,
    comment: null,
    price: 0,
    discount_rate: null,
    is_adult: false,
    tags: [],
    maker: null,
    ...overrides,
  };
}

function gameItem(overrides: Partial<GameItem> = {}): GameItem {
  return {
    product_id: "g1",
    title: "Game",
    title_ruby: null,
    game_type: "GCL",
    package_image_url: null,
    is_adult: false,
    is_favorite: false,
    is_download_game: true,
    target_os_display: null,
    ...overrides,
  };
}

test("recently checked map filters invalid rows and keeps seven newest", () => {
  const valid = {
    product_id: "p1",
    title: "T",
    image_url: null,
    is_adult: false,
  };
  const rows = Array.from({ length: 10 }, (_, index) => ({ ...valid, product_id: `p${index}` }));
  const parsed = parseRecentlyCheckedMap({
    scope: [valid, { product_id: 42 }, ...rows],
    broken: "not-an-array",
  });
  expect(parsed.scope).toHaveLength(7);
  expect(parsed.scope[0].product_id).toBe("p1");
  expect(parsed.broken).toBeUndefined();
});

test("hero audio values are clamped and malformed values return null", () => {
  expect(parseStoredHeroAudio({ volume: 3, muted: false })).toEqual({ volume: 1, muted: false });
  expect(parseStoredHeroAudio({ volume: -2 })).toEqual({ volume: 0 });
  expect(parseStoredHeroAudio({ volume: "loud" })).toEqual({});
  expect(parseStoredHeroAudio([])).toBeNull();
  expect(parseStoredHeroAudio(null)).toBeNull();
});

test("legacy localStorage entries migrate and are removed", () => {
  const storage = new FakeStorage();
  storage.setItem(
    `${RECENTLY_CHECKED_STORAGE_KEY}:guest:general`,
    JSON.stringify([{ product_id: "p1", title: "T", image_url: null, is_adult: false }])
  );
  storage.setItem(`${RECENTLY_CHECKED_STORAGE_KEY}:guest:adult`, JSON.stringify([{ bad: true }]));
  storage.setItem(HERO_AUDIO_STORAGE_KEY, JSON.stringify({ volume: 0.4, muted: true }));
  const result = migrateLegacyRecentlyChecked(storage as unknown as Storage);
  expect(result.migrated).toBe(true);
  expect(result.map["guest:general"]).toHaveLength(1);
  expect(result.map["guest:adult"]).toEqual([]);
  expect(storage.length).toBe(1);
  expect(recentlyCheckedScope(null, true)).toBe("guest:adult");
  expect(recentlyCheckedScope("a b", false)).toBe("a%20b:general");
});

test("catalog filters apply the paid-floor and play-type rules", () => {
  const items = [
    homeItem({ product_id: "free", price: 0 }),
    homeItem({ product_id: "paid", price: 1200 }),
    homeItem({ product_id: "browser", price: 0, platform_name: "ブラウザ" }),
  ];
  expect(
    filterCatalogItems(items, { floor: "paid", playType: "all" }).map((i) => i.product_id)
  ).toEqual(["paid"]);
  expect(
    filterCatalogItems(items, { floor: "free", playType: "download" }).map((i) => i.product_id)
  ).toEqual(["free", "paid"]);
  expect(
    filterCatalogItems(items, { floor: "free", playType: "browser" }).map((i) => i.product_id)
  ).toEqual(["browser"]);
  expect(catalogOsParam("windows")).toBe("win");
  expect(catalogOsParam("mac")).toBe("mac");
  expect(catalogOsParam("all")).toBe("");
  expect(
    catalogCacheKey({
      floor: "free",
      sort: 0,
      keyword: "  game ",
      genre: "",
      maker: "",
      os: "windows",
      isAdult: false,
      page: 2,
    })
  ).toBe("free|0|game|||win|general|2");
});

test("download formatting and ETA labels handle edge cases", () => {
  expect(formatBytes(0)).toBe("0 MB");
  expect(formatBytes(5 * 1024 * 1024)).toBe("5.0 MB");
  expect(formatBytes(2 * 1024 * 1024 * 1024)).toBe("2.00 GB");
  const task = {
    product_id: "p1",
    title: "T",
    current_file: "",
    current_file_index: 0,
    total_files: 1,
    downloaded_bytes: 0,
    total_bytes: 3_600_000_000,
    percentage: 0,
    speed_mbps: 1,
    is_paused: false,
    is_finished: false,
    error: null,
    status: "downloading",
  } satisfies DownloadTask;
  expect(etaLabel(task)).toBe("1:00:00");
  expect(etaLabel({ ...task, queued: true })).toBe("");
  expect(etaLabel({ ...task, speed_mbps: 0 })).toBe("");
  expect(etaLabel({ ...task, downloaded_bytes: task.total_bytes })).toBe("");
});

test("mission helpers and links localize rewards and pick the right host", () => {
  expect(missionUrl(false, "/medal/")).toBe("https://mission.games.dmm.com/medal/");
  expect(missionUrl(true, "/medal/history/")).toBe(
    "https://mission.games.dmm.co.jp/medal/history/"
  );
  expect(missionProfileRegistrationUrl(false)).toBe(
    "https://personal.games.dmm.com/profile/regist/"
  );
  expect(supportUrl()).toBe("https://support.dmm.com/");
  expect(missionRewardLabel({ m_medal: 5, dmm_point: 0, gr_point: 2 }, t)).toBe(
    "mission_medal_amount:5 / mission_gr_point_amount:2"
  );
  expect(missionRewardLabel({ m_medal: 0, dmm_point: 0, gr_point: 0 }, t)).toBe("none");
  expect(
    missionRewardStatus(
      {
        reward_type: "mission",
        m_medal: 1,
        dmm_point: 0,
        gr_point: 0,
        partially_failed: true,
      },
      t
    )
  ).toBe("mission_rewards_partially_received:mission_medal_amount:1");
  const catalog = {
    limited: [],
    daily: [{ status: "achieved" }],
    weekly: [],
    monthly: [],
  } as unknown as MissionCatalogData;
  expect(hasClaimableMission(catalog)).toBe(true);
  expect(hasClaimableMission(null)).toBe(false);
  expect(buildProductSearchFallbackUrl("A/B", false)).toBe(
    "https://www.dmm.com/search/=/searchstr=A%20B/n1=FgRCW19Z/"
  );
  expect(buildProductSearchFallbackUrl("  ", true)).toBe("https://games.dmm.co.jp/");
});

test("context menus show installed and store actions with their flags", () => {
  const calls: string[] = [];
  const actions: ProductActions = {
    is_create_shortcut: true,
    is_file_check: true,
    is_module_install: true,
    is_uninstall: true,
    is_disp_installed_dir: true,
    is_agreement_cancelable: false,
    is_resend_serial: true,
  };
  const deps: GameContextActions = {
    installed: true,
    togglePin: () => calls.push("pin"),
    hideFromMyGames: () => calls.push("hide"),
    showInfo: () => calls.push("info"),
    openDownload: () => calls.push("download"),
    linkExistingInstall: () => calls.push("link"),
    launch: () => calls.push("launch"),
    checkUpdate: () => calls.push("update"),
    verifyFiles: () => calls.push("verify"),
    openProperties: () => calls.push("properties"),
    openFolder: () => calls.push("folder"),
    createShortcuts: () => calls.push("shortcut"),
    uninstall: () => calls.push("uninstall"),
    resendSerial: () => calls.push("serial"),
    showModuleUnavailable: () => calls.push("module"),
    removeFromMyGames: () => calls.push("remove"),
  };
  const installedItems = gameContextItems(gameItem(), actions, false, deps, t);
  for (const item of installedItems) item.action?.();
  expect(calls).toContain("launch");
  expect(calls).toContain("verify");
  expect(calls).toContain("serial");
  expect(calls).toContain("module");
  expect(calls).not.toContain("download");

  const uninstalled = gameContextItems(gameItem(), null, true, { ...deps, installed: false }, t);
  expect(uninstalled.some((item) => item.label === "downloads")).toBe(true);
  expect(uninstalled.some((item) => item.label === "play_2")).toBe(false);

  const storeCalls: string[] = [];
  const storeItems = storeContextItems(
    homeItem({ product_id: "p2", price: 500, link_url: "https://example.test/p2" }),
    {
      installed: false,
      openDetail: () => storeCalls.push("detail"),
      handleStoreAction: () => storeCalls.push("action"),
      openExternal: () => storeCalls.push("external"),
    },
    t
  );
  expect(storeItems.map((item) => item.label)).toEqual(["view_details", "buy", "open_store_page"]);
  for (const item of storeItems) item.action?.();
  expect(storeCalls).toEqual(["detail", "action", "external"]);
});
