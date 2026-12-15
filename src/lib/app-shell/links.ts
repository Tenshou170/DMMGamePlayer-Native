import { storeHost } from "../dmm-link-router.js";

export function buildProductSearchFallbackUrl(title: string | undefined, isAdult: boolean): string {
  const host = isAdult ? "https://www.dmm.co.jp" : "https://www.dmm.com";
  const cleaned = title?.trim().replace(/\//g, " ");
  return cleaned
    ? `${host}/search/=/searchstr=${encodeURIComponent(cleaned)}/n1=FgRCW19Z/`
    : `${storeHost(isAdult)}/`;
}

/** Purchases stay outside the app; only the fixed official product page is offered. */
export type PurchaseModalContext = {
  title?: string;
  url?: string | null;
  urlPromise?: Promise<string> | null;
  isAdult?: boolean;
};
