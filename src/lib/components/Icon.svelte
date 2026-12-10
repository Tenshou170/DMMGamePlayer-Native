<script lang="ts" module>
  /** Symbolic icon set, drawn on the 16px grid the freedesktop themes use. */
  export type IconName =
    | "close"
    | "search"
    | "play"
    | "pause"
    | "refresh"
    | "settings"
    | "eye-off"
    | "pin"
    | "external"
    | "chevron-down"
    | "chevron-left"
    | "chevron-right"
    | "check"
    | "plus"
    | "trash"
    | "folder"
    | "block"
    | "download"
    | "info"
    | "warning"
    | "gift"
    | "lock"
    | "bell"
    | "tag"
    | "coin"
    | "cart"
    | "person";
</script>

<script lang="ts">
  /**
   * Inline symbolic icon.
   *
   * Stroke-based on a 16×16 grid and painted with `currentColor`, like a
   * `*-symbolic.svg` from the desktop icon theme — but inline, because a WebKitGTK
   * webview cannot read the GTK icon theme or recolour an external SVG.
   *
   * Pass `label` for icon-only buttons: it becomes the SVG `<title>` (native tooltip)
   * and the accessible name, so `✕`-style glyphs are not read out as "multiplication x".
   */
  let {
    name,
    size = 16,
    label,
  }: { name: IconName; size?: number; label?: string } = $props();

  const paths: Record<IconName, string> = {
    close: "M4 4l8 8M12 4l-8 8",
    search: "M6.9 2.6a4.3 4.3 0 1 0 0 8.6 4.3 4.3 0 0 0 0-8.6zM10.1 10.1 13.8 13.8",
    play: "M5.2 3.4 12.4 8l-7.2 4.6z",
    pause: "M6.1 3.6v8.8M9.9 3.6v8.8",
    refresh: "M12.9 6.6A5.2 5.2 0 1 0 13 8.9M13 2.9v3.7h-3.7",
    settings:
      "M8 5.9a2.1 2.1 0 1 0 0 4.2 2.1 2.1 0 0 0 0-4.2zM8 1.6v1.7M8 12.7v1.7M1.6 8h1.7M12.7 8h1.7M3.5 3.5l1.2 1.2M11.3 11.3l1.2 1.2M12.5 3.5l-1.2 1.2M4.7 11.3l-1.2 1.2",
    "eye-off":
      "M2.6 2.6l10.8 10.8M6.7 6.9a1.9 1.9 0 0 0 2.6 2.6M4.6 4.9C3 5.9 2 7 2 8c0 1.7 2.7 3.4 6 3.4 1 0 1.9-.2 2.7-.6M8 4.6c3.3 0 6 1.7 6 3.4 0 .6-.3 1.2-.9 1.7",
    pin: "M10.9 2.6 13.4 5.1M11.9 3.6 8.1 7.4l-2.9.9 2.5 2.5.9-2.9 3.8-3.8M4.9 11.1 2.6 13.4",
    external: "M6.2 3.6H3.6v8.8h8.8V9.8M9.4 3.6H12.4v3M12.4 3.6 7.4 8.6",
    "chevron-down": "M4 6.2 8 10.2l4-4",
    "chevron-left": "M10 3.6 5.6 8 10 12.4",
    "chevron-right": "M6 3.6 10.4 8 6 12.4",
    check: "M3.4 8.4 6.4 11.4 12.6 4.6",
    plus: "M8 3.6v8.8M3.6 8h8.8",
    trash: "M3.4 4.9h9.2M6.1 4.9V3.5h3.8v1.4M5 4.9l.6 8.1h4.8L11 4.9M6.8 7.3v4M9.2 7.3v4",
    folder: "M2.4 4.4h4.2l1.2 1.5h5.8v6.7H2.4z",
    block: "M8 2.4a5.6 5.6 0 1 0 0 11.2A5.6 5.6 0 0 0 8 2.4zM4.1 4.1l7.8 7.8",
    download: "M8 2.4v7M5 7l3 3 3-3M3 12.6h10",
    info: "M8 2.4a5.6 5.6 0 1 0 0 11.2A5.6 5.6 0 0 0 8 2.4zM8 7.2v4M8 5.1v.2",
    warning: "M8 2.4 14 13.4H2zM8 6.4v3.2M8 11.4v.2",
    gift: "M2.6 6.5h10.8v6.9H2.6zM8 6.5v6.9M2.6 6.5V4.7h10.8v1.8M8 4.7c-1.7 0-3-.6-3-1.6S6.3 1.5 8 4.7zM8 4.7c1.7 0 3-.6 3-1.6S9.7 1.5 8 4.7z",
    lock: "M4.2 7V5.6a3.8 3.8 0 0 1 7.6 0V7M3 7h10v6H3zM8 9.2v1.7",
    bell: "M8 2.4c-2 0-3.2 1.3-3.2 3.2 0 3-1.3 4-1.3 4h9s-1.3-1-1.3-4c0-1.9-1.2-3.2-3.2-3.2zM6.6 12.1a1.5 1.5 0 0 0 2.8 0",
    tag: "M7.9 2.4H3.4v4.5l5.6 5.6 4.5-4.5zM5.4 4.4v.2",
    coin: "M8 2.4a5.6 5.6 0 1 0 0 11.2A5.6 5.6 0 0 0 8 2.4zM6.2 5.6 8 8l1.8-2.4M8 8v3M6.4 9.2h3.2M6.4 10.8h3.2",
    cart: "M2.4 2.6h1.7l1.7 7.2h6.1l1.5-5.2H5M6.6 12.4a.6.6 0 1 0 0 1.2.6.6 0 0 0 0-1.2zM11.6 12.4a.6.6 0 1 0 0 1.2.6.6 0 0 0 0-1.2z",
    person: "M8 2.9a2.6 2.6 0 1 0 0 5.2 2.6 2.6 0 0 0 0-5.2zM3.2 13.1c0-2.4 2.1-3.9 4.8-3.9s4.8 1.5 4.8 3.9",
  };
</script>

<svg
  class="dmm-icon"
  width={size}
  height={size}
  viewBox="0 0 16 16"
  fill="none"
  stroke="currentColor"
  stroke-width="1.5"
  stroke-linecap="round"
  stroke-linejoin="round"
  role={label ? "img" : undefined}
  aria-label={label}
  aria-hidden={label ? undefined : "true"}
>
  {#if label}<title>{label}</title>{/if}
  <path d={paths[name]} />
</svg>
