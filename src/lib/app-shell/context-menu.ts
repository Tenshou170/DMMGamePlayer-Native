import type { ContextMenuItem } from "../components/AppContextMenu.svelte";
import { actionLabel, gameAccess } from "../gameMeta.js";
import type { GameItem, HomeGameItem, ProductActions } from "../types.js";

export type Translator = (key: string, vars?: Record<string, string | number>) => string;

export interface GameContextActions {
  installed: boolean;
  togglePin: (game: GameItem) => void;
  hideFromMyGames: (game: GameItem) => void;
  showInfo: (game: GameItem) => void;
  openDownload: (game: GameItem) => void;
  linkExistingInstall: (game: GameItem) => void;
  launch: (game: GameItem) => void;
  checkUpdate: (game: GameItem) => void;
  verifyFiles: (game: GameItem) => void;
  openProperties: (game: GameItem) => void;
  openFolder: (game: GameItem) => void;
  createShortcuts: (game: GameItem) => void;
  uninstall: (game: GameItem) => void;
  resendSerial: (game: GameItem) => void;
  showModuleUnavailable: () => void;
  removeFromMyGames: (game: GameItem) => void;
}

/** Menu entries follow the installed state first, then the title's own action flags. */
export function gameContextItems(
  game: GameItem,
  actions: ProductActions | null | undefined,
  actionsPending: boolean,
  deps: GameContextActions,
  t: Translator
): ContextMenuItem[] {
  // The endpoint falls back to all-false when it cannot be reached; an all-false answer must
  // not empty the menu, so gating only applies once at least one flag is set.
  const flags =
    actions &&
    (actions.is_create_shortcut ||
      actions.is_file_check ||
      actions.is_uninstall ||
      actions.is_disp_installed_dir ||
      actions.is_resend_serial ||
      actions.is_module_install)
      ? actions
      : null;
  const items: ContextMenuItem[] = [
    {
      icon: "pin",
      label: game.is_favorite ? t("unpin_from_top") : t("pin_to_top"),
      action: () => deps.togglePin(game),
    },
    { icon: "eye-off", label: t("hide_in_my_games_2"), action: () => deps.hideFromMyGames(game) },
    { icon: "info", label: t("game_info"), action: () => deps.showInfo(game) },
    { separator: true, label: "" },
  ];

  if (!deps.installed) {
    // Nothing below applies before the game is on disk.
    items.push({
      icon: "download",
      label: t("downloads"),
      action: () => deps.openDownload(game),
    });
    items.push({
      icon: "folder",
      label: t("choose_existing_install"),
      action: () => deps.linkExistingInstall(game),
    });
  } else {
    items.push({ icon: "play", label: t("play_2"), action: () => deps.launch(game) });
    items.push({
      icon: "refresh",
      label: t("check_for_updates"),
      action: () => deps.checkUpdate(game),
    });
    if (flags?.is_file_check !== false) {
      items.push({
        icon: "check",
        label: t("verify_game_files"),
        disabled: actionsPending,
        action: () => deps.verifyFiles(game),
      });
    }
    items.push({
      icon: "settings",
      label: t("launch_settings"),
      action: () => deps.openProperties(game),
    });
    if (flags?.is_disp_installed_dir !== false) {
      items.push({
        icon: "folder",
        label: t("open_install_folder"),
        disabled: actionsPending,
        action: () => deps.openFolder(game),
      });
    }
    if (flags?.is_create_shortcut !== false) {
      items.push({
        icon: "external",
        label: t("create_shortcut"),
        disabled: actionsPending,
        action: () => deps.createShortcuts(game),
      });
    }
    if (flags?.is_uninstall !== false) {
      items.push({ separator: true, label: "" });
      items.push({
        icon: "trash",
        label: t("uninstall"),
        danger: true,
        disabled: actionsPending,
        action: () => deps.uninstall(game),
      });
    }
  }

  if (flags?.is_resend_serial) {
    items.push({
      icon: "external",
      label: t("resend_serial_code"),
      disabled: actionsPending,
      action: () => deps.resendSerial(game),
    });
  }
  if (deps.installed && flags?.is_module_install) {
    items.push({
      icon: "info",
      label: t("external_modules_linux_unavailable"),
      action: () => deps.showModuleUnavailable(),
    });
  }

  items.push({ separator: true, label: "" });
  items.push({
    icon: "block",
    label: t("remove_from_my_games_2"),
    danger: true,
    action: () => deps.removeFromMyGames(game),
  });
  return items;
}

export interface StoreContextActions {
  installed: boolean;
  openDetail: (item: HomeGameItem) => void;
  handleStoreAction: (item: HomeGameItem) => void;
  openExternal: (url: string) => void;
}

export function storeContextItems(
  item: HomeGameItem,
  deps: StoreContextActions,
  t: Translator
): ContextMenuItem[] {
  const access = gameAccess(item);
  // Same handler the card's button uses, so the menu cannot drift from the CTA:
  // browser titles open their page, paid ones go to the basket, the rest download.
  const items: ContextMenuItem[] = [
    { icon: "info", label: t("view_details"), action: () => deps.openDetail(item) },
    {
      icon: access === "browser" ? "external" : access === "paid" ? "cart" : "download",
      label: t(actionLabel(item, deps.installed)),
      action: () => deps.handleStoreAction(item),
    },
  ];
  // Browser titles expose a public detail page; install-only titles do not.
  if (item.link_url && /^https?:\/\//i.test(item.link_url)) {
    items.push({
      label: t("open_store_page"),
      action: () => deps.openExternal(item.link_url as string),
    });
  }
  return items;
}
