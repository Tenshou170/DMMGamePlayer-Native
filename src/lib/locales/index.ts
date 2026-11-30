import en from "./en";
import ja from "./ja";

export type Locale = "ja" | "en";
export type LocaleCatalog = Record<string, string>;

/** Add a locale here plus its catalog file; the selector and `t()` pick it up automatically. */
export const catalogs: Record<Locale, LocaleCatalog> = { ja, en };

export const locales: { code: Locale; label: string }[] = [
  { code: "ja", label: "language_japanese" },
  { code: "en", label: "language_english" },
];

export const DEFAULT_LOCALE: Locale = "ja";
