import type { BrowserGame, GameCustomConfig, GameItem } from "#lib/types.js";
import type { Locale } from "#lib/i18n.svelte";

export type LibraryFloor = "all" | "general" | "adult";
export type LibraryFormat = "downloads" | "browser";
export type LibraryInstallState = "all" | "installed" | "uninstalled";
export type LibrarySort = "recent" | "title" | "playtime";

export function countDownloadGames(games: GameItem[]) {
  let general = 0;
  let adult = 0;
  for (const game of games) {
    if (!game.is_download_game) continue;
    if (game.is_adult) adult += 1;
    else general += 1;
  }
  return { all: general + adult, general, adult };
}

export function countBrowserGames(games: BrowserGame[]) {
  let general = 0;
  let adult = 0;
  for (const game of games) {
    if (game.is_adult) adult += 1;
    else general += 1;
  }
  return { all: general + adult, general, adult };
}

export function filterBrowserGames(options: {
  games: BrowserGame[];
  floor: LibraryFloor;
  search: string;
  favoriteOnly: boolean;
  sort: LibrarySort;
  locale: Locale;
  gameConfigs: Record<string, GameCustomConfig>;
}): BrowserGame[] {
  const search = options.search.trim().toLowerCase();
  const list = options.games.filter((game) => {
    if (options.floor === "general" && game.is_adult) return false;
    if (options.floor === "adult" && !game.is_adult) return false;
    if (options.favoriteOnly && !game.is_favorite) return false;
    return (
      search === "" ||
      game.title.toLowerCase().includes(search) ||
      game.product_id.toLowerCase().includes(search)
    );
  });

  if (options.sort === "title") {
    return [...list].sort((a, b) => a.title.localeCompare(b.title, options.locale));
  }
  if (options.sort === "playtime") {
    return [...list].sort(
      (a, b) =>
        (options.gameConfigs[b.product_id]?.playtime_seconds ?? 0) -
        (options.gameConfigs[a.product_id]?.playtime_seconds ?? 0),
    );
  }
  return [...list].sort((a, b) => (b.last_played || "").localeCompare(a.last_played || ""));
}

export function filterLibraryGames(options: {
  games: GameItem[];
  installedIds: ReadonlySet<string>;
  floor: LibraryFloor;
  installState: LibraryInstallState;
  search: string;
  updateIds: ReadonlySet<string>;
  updateOnly: boolean;
  favoriteOnly: boolean;
  sort: LibrarySort;
  locale: Locale;
  gameConfigs: Record<string, GameCustomConfig>;
}): GameItem[] {
  const search = options.search.trim().toLowerCase();
  const list = options.games.filter((game) => {
    if (!game.is_download_game) return false;
    if (options.floor === "general" && game.is_adult) return false;
    if (options.floor === "adult" && !game.is_adult) return false;

    const installed = options.installedIds.has(game.product_id);
    if (options.installState === "installed" && !installed) return false;
    if (options.installState === "uninstalled" && installed) return false;

    const matchSearch =
      search === "" ||
      game.title.toLowerCase().includes(search) ||
      (game.title_ruby && game.title_ruby.toLowerCase().includes(search)) ||
      game.product_id.toLowerCase().includes(search);
    const matchUpdate = !options.updateOnly || options.updateIds.has(game.product_id);
    const matchFavorite = !options.favoriteOnly || Boolean(game.is_favorite);
    return matchSearch && matchUpdate && matchFavorite;
  });

  if (options.sort === "title") {
    return [...list].sort((a, b) => a.title.localeCompare(b.title, options.locale));
  }
  if (options.sort === "playtime") {
    return [...list].sort((a, b) => {
      const playtimeA =
        (a.total_play_time ?? 0) +
        (options.gameConfigs[a.product_id]?.playtime_seconds ?? 0);
      const playtimeB =
        (b.total_play_time ?? 0) +
        (options.gameConfigs[b.product_id]?.playtime_seconds ?? 0);
      return playtimeB - playtimeA;
    });
  }
  return [...list].sort((a, b) => (b.last_played || "").localeCompare(a.last_played || ""));
}
