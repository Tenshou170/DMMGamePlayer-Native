import type { GameItem, HomeGameItem, UserRankInfo } from "#lib/types.js";
import type { Locale } from "#lib/i18n.svelte";

/**
 * How a store item is played, which decides both its badge and its main action.
 *
 * - `browser`  — runs on DMM's web player; only a browser can start it
 * - `premium`  — 遊び放題: installed through the client like a download title
 * - `paid`     — priced title; purchase actions are blocked in this client
 * - `free`     — free install title (基本無料 / DMM GAMES)
 */
export type GameAccess = "browser" | "premium" | "paid" | "free";
export type GameAccessLabelKey = "browser" | "subscription" | "paid" | "free";
export type GameActionLabelKey =
  | "play_in_browser"
  | "play_subscription_game"
  | "download_subscription_game"
  | "buy"
  | "play_2"
  | "download_game";

export function gameAccess(item: HomeGameItem): GameAccess {
  // Search results carry `platform_name`, but the shelf endpoints (new release, rankings,
  // recommend) leave it empty even for browser titles; there `link.page_link_type:"external"`
  // is the only signal. Those titles have no client build: `/v5/detail/*` answers rc 900.
  if (item.platform_name === "ブラウザ" || item.link_type === "external") return "browser";
  if (item.floor === "premium") return "premium";
  if (item.price !== null && item.price !== undefined && item.price > 0) return "paid";
  return "free";
}

/** Short badge shown on cards, in the catalogue and in the detail flyout. */
export function accessLabel(access: GameAccess): GameAccessLabelKey {
  switch (access) {
    case "browser":
      return "browser";
    case "premium":
      return "subscription";
    case "paid":
      return "paid";
    case "free":
      return "free";
  }
}

/** Spans in seconds; each entry renders every duration below its own `span`. */
const RELATIVE_UNITS = [
  { unit: "second", per: 1, span: 60 },
  { unit: "minute", per: 60, span: 3_600 },
  { unit: "hour", per: 3_600, span: 86_400 },
  { unit: "day", per: 86_400, span: 86_400 * 30 },
  { unit: "month", per: 2_629_800, span: 31_557_600 },
  { unit: "year", per: 31_557_600, span: Number.POSITIVE_INFINITY },
] as const;

/**
 * Latest play time for a card subtitle.
 *
 * The API's `latest_playing_relative_text` is localised by DMM in Japanese only, so every other
 * locale recomputes the same fact from the ISO `last_played` timestamp the item also carries.
 * Japanese keeps the server wording so it matches the official client.
 */
/** Only these two fields are needed, and both `GameItem` and `HomeGameItem` carry them. */
type PlayedFields = Pick<GameItem, "last_played" | "last_played_text">;

export function playedLabel(item: PlayedFields, locale: Locale): string {
  const apiText = item.last_played_text ?? "";
  if (locale === "ja" || !item.last_played) return apiText;
  const played = Date.parse(item.last_played);
  if (Number.isNaN(played)) return apiText;
  const seconds = (played - Date.now()) / 1000;
  const abs = Math.abs(seconds);
  const { unit, per } =
    RELATIVE_UNITS.find((candidate) => abs < candidate.span) ?? RELATIVE_UNITS[5];
  return new Intl.RelativeTimeFormat(locale, { numeric: "auto" }).format(
    Math.round(seconds / per),
    unit
  );
}

export function platformLabel(item: HomeGameItem): string {
  if (gameAccess(item) === "browser") return "browser";
  if (!item.platform_name || item.platform_name === "ダウンロード") return "download_type";
  return item.platform_name;
}

/** Label of the primary button for a card in this state. */
export function actionLabel(item: HomeGameItem, installed: boolean): GameActionLabelKey {
  switch (gameAccess(item)) {
    case "browser":
      return "play_in_browser";
    case "premium":
      return installed ? "play_subscription_game" : "download_subscription_game";
    case "paid":
      return "buy";
    case "free":
      return installed ? "play_2" : "download_game";
  }
}

/** gauge_rank_rate arrives as a 0..1 ratio; tolerate a 0..100 percentage too. */
export function rankGaugePercent(rank: UserRankInfo): number {
  const raw = rank.gauge_rank_rate <= 1 ? rank.gauge_rank_rate * 100 : rank.gauge_rank_rate;
  return Math.max(0, Math.min(100, raw));
}
