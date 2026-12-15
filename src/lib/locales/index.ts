import en from "./en";
import ja from "./ja";
import zh from "./zh";

export type Locale = "ja" | "en" | "zh";
export type LocaleCatalog = Record<string, string>;

/** Add a locale here plus its catalog file; the selector and `t()` pick it up automatically. */
export const catalogs: Record<Locale, LocaleCatalog> = { ja, en, zh };

export const locales: { code: Locale; label: string }[] = [
  { code: "ja", label: "language_japanese" },
  { code: "en", label: "language_english" },
  { code: "zh", label: "language_simplified_chinese" },
];

export const DEFAULT_LOCALE: Locale = "ja";
