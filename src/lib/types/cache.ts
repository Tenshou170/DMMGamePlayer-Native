
/** A startup warning about a config file; `key` is a locale catalog key. */
export interface ConfigWarning {
  key: string;
  vars: Record<string, string>;
}

/** Last-good shelf snapshots kept in `$XDG_CACHE_HOME/dmmgp-native/ui-cache.json`. */


/** Last-good shelf snapshots kept in `$XDG_CACHE_HOME/dmmgp-native/ui-cache.json`. */
export type UiCache = Record<string, { at: number; value: unknown }>;
