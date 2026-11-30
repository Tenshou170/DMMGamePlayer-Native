import type { HomeGameItem } from "./catalog";

export interface GameItem {
  product_id: string;
  title: string;
  title_ruby: string | null;
  game_type: string;
  package_image_url: string | null;
  is_adult: boolean;
  is_favorite: boolean | null;
  is_download_game: boolean;
  target_os_display: string | null;
  last_played?: string | null;
  last_played_text?: string | null;
  is_new_release?: boolean;
  /** Registered for release but not playable yet (`is_pre_registered`). */
  is_pre_registered?: boolean;
  is_subscription?: boolean;
  total_play_time?: number;
  expiration_at?: string | null;
  is_expiration_for_play?: boolean;
}
export interface GameUpdateStatus {
  product_id: string;
  game_type: string | null;
  installed_version: string | null;
  latest_version: string | null;
  has_update: boolean;
}
export interface UpdateInfo {
  product_id: string;
  game_type: string;
  latest_version: string;
}
export interface BrowserGame {
  product_id: string;
  title: string;
  image_url: string | null;
  game_type: string | null;
  is_adult: boolean;
  last_played?: string | null;
  last_played_text: string | null;
  is_favorite: boolean;
}
export interface DeletedGame {
  product_id: string;
  title: string;
  image_url: string | null;
}

/** One EULA entry from `/v5/agreement`; shown before a game's first install. */
export interface GameAgreement {
  id: number;
  title: string;
  agreement: string;
  sort: number;
}


export const GAME_TYPE_GENERAL = "GCL";

export const GAME_TYPE_ADULT = "ACL";

/** Adapt a store/catalog entry to the shape the download dialog expects. */
export function homeToGameItem(item: HomeGameItem): GameItem {
  return {
    product_id: item.product_id,
    title: item.title,
    title_ruby: null,
    game_type: item.is_adult ? GAME_TYPE_ADULT : GAME_TYPE_GENERAL,
    package_image_url: item.image_url,
    is_adult: item.is_adult,
    is_favorite: false,
    is_download_game: true,
    target_os_display: "Windows",
    last_played: null,
    last_played_text: null,
    is_new_release: false,
    is_pre_registered: false,
    is_subscription: false,
    total_play_time: 0,
  };
}

