// UI and backend error messages use symbolic keys.
import { catalogs, DEFAULT_LOCALE, locales, type Locale } from "./locales";

export { locales };
export type { Locale };

const STORAGE_KEY = "dmmgp-native-locale";

/** `app.html` bakes in `lang="en"`; keep the document language aligned with the selected locale. */
function applyDocumentLang(next: Locale) {
  if (typeof document !== "undefined") document.documentElement.lang = next;
}

function initialLocale(): Locale {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    if (stored && stored in catalogs) return stored as Locale;
  } catch {
    /* no storage available */
  }
  return DEFAULT_LOCALE;
}

const savedLocale = initialLocale();
let current = $state<Locale>(savedLocale);
applyDocumentLang(savedLocale);

export function locale(): Locale {
  return current;
}

export function setLocale(next: Locale) {
  current = next;
  try {
    localStorage.setItem(STORAGE_KEY, next);
  } catch {
    /* no storage available */
  }
  applyDocumentLang(next);
}

export function t(key: string, vars?: Record<string, string | number>): string {
  const text = catalogs[current][key] ?? key;
  if (!vars) return text;
  return text.replace(/\{(\w+)\}/g, (match, name: string) =>
    name in vars ? String(vars[name]) : match
  );
}
