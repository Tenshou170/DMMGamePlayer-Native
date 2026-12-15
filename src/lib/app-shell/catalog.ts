import type { FacetOption, HomeGameItem, StoreFloor } from "../types.js";

export type CatalogOs = "all" | "windows" | "mac";
export type CatalogPlayType = "all" | "download" | "browser";

/** One loaded catalogue page, cached so paging back and forth is instant. */
export type CatalogPage = {
  items: HomeGameItem[];
  total: number;
  pageTitle: string | null;
  makerFacets: FacetOption[];
  genreFacets: FacetOption[];
  page: number;
};

/** `os` is a server-side filter (`win` / `mac`); empty means every OS. */
export function catalogOsParam(os: CatalogOs): string {
  return os === "windows" ? "win" : os === "mac" ? "mac" : "";
}

/**
 * Paid-floor responses can contain zero-priced items, so hide them alongside the local
 * play-type filter. Supported OS stays server-side to keep paging and totals consistent.
 */
export function filterCatalogItems(
  list: HomeGameItem[],
  options: { floor: StoreFloor; playType: CatalogPlayType }
): HomeGameItem[] {
  const paidItems =
    options.floor === "paid" ? list.filter((item) => item.price != null && item.price > 0) : list;
  if (options.playType === "all") return paidItems;
  return paidItems.filter((item) =>
    options.playType === "download"
      ? (item.platform_name || "ダウンロード") === "ダウンロード"
      : item.platform_name === "ブラウザ"
  );
}

export function catalogCacheKey(options: {
  floor: StoreFloor;
  sort: number;
  keyword: string;
  genre: string;
  maker: string;
  os: CatalogOs;
  isAdult: boolean;
  page: number;
}): string {
  return [
    options.floor,
    options.sort,
    options.keyword.trim(),
    options.genre,
    options.maker,
    catalogOsParam(options.os),
    options.isAdult ? "adult" : "general",
    options.page,
  ].join("|");
}
