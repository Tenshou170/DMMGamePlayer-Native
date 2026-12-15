import type { RecentlyCheckedGame } from "../types.js";

/** Legacy localStorage keys; migrated once into `$XDG_CONFIG_HOME/dmmgp-native/ui-state.json`. */
export const RECENTLY_CHECKED_STORAGE_KEY = "dmmgp-native-recently-checked";
export const HERO_AUDIO_STORAGE_KEY = "dmm-hero-audio";

export type StoredHeroAudio = {
  volume?: number;
  muted?: boolean;
};

/** Account-and-service scoped key for the recently checked games list. */
export function recentlyCheckedScope(
  userId: string | null | undefined,
  targetAdult: boolean
): string {
  return `${encodeURIComponent(userId ?? "guest")}:${targetAdult ? "adult" : "general"}`;
}

export function isRecentlyCheckedGame(value: unknown): value is RecentlyCheckedGame {
  if (!value || typeof value !== "object") return false;
  const item = value as Record<string, unknown>;
  return (
    typeof item.product_id === "string" &&
    typeof item.title === "string" &&
    (typeof item.image_url === "string" || item.image_url === null) &&
    typeof item.is_adult === "boolean"
  );
}

export function isStoredAudio(value: unknown): value is { volume?: unknown; muted?: unknown } {
  return Boolean(value) && typeof value === "object" && !Array.isArray(value);
}

export function parseRecentlyCheckedMap(value: unknown): Record<string, RecentlyCheckedGame[]> {
  const parsed: Record<string, RecentlyCheckedGame[]> = {};
  if (!value || typeof value !== "object" || Array.isArray(value)) return parsed;
  for (const [scope, list] of Object.entries(value as Record<string, unknown>)) {
    if (!Array.isArray(list)) continue;
    parsed[scope] = list.filter(isRecentlyCheckedGame).slice(0, 7);
  }
  return parsed;
}

/** Keep only valid audio values; a missing or malformed value returns `null`. */
export function parseStoredHeroAudio(value: unknown): StoredHeroAudio | null {
  if (!isStoredAudio(value)) return null;
  const parsed: StoredHeroAudio = {};
  if (typeof value.volume === "number" && Number.isFinite(value.volume)) {
    parsed.volume = Math.min(1, Math.max(0, value.volume));
  }
  if (typeof value.muted === "boolean") parsed.muted = value.muted;
  return parsed;
}

function browserStorage(): Storage | null {
  try {
    return typeof localStorage === "undefined" ? null : localStorage;
  } catch {
    return null;
  }
}

export function readLegacyHeroAudio(storage: Storage | null = browserStorage()): unknown {
  try {
    if (!storage) return null;
    return JSON.parse(storage.getItem(HERO_AUDIO_STORAGE_KEY) ?? "null");
  } catch {
    return null;
  }
}

/** Move legacy per-scope localStorage lists out and remove the old keys. */
export function migrateLegacyRecentlyChecked(storage: Storage | null = browserStorage()): {
  map: Record<string, RecentlyCheckedGame[]>;
  migrated: boolean;
} {
  const map: Record<string, RecentlyCheckedGame[]> = {};
  let migrated = false;
  try {
    if (!storage) return { map, migrated };
    for (let index = storage.length - 1; index >= 0; index--) {
      const key = storage.key(index);
      if (!key?.startsWith(`${RECENTLY_CHECKED_STORAGE_KEY}:`)) continue;
      const scope = key.slice(RECENTLY_CHECKED_STORAGE_KEY.length + 1);
      try {
        const parsed: unknown = JSON.parse(storage.getItem(key) ?? "null");
        if (Array.isArray(parsed)) {
          map[scope] = parsed.filter(isRecentlyCheckedGame).slice(0, 7);
        }
      } catch {
        /* drop the broken legacy entry */
      }
      storage.removeItem(key);
      migrated = true;
    }
  } catch {
    /* storage unavailable */
  }
  return { map, migrated };
}
