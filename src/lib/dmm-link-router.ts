import type { GameItem, ParsedDmmUri } from "#lib/types.js";

type SubscriptionPage = "top" | "titles" | "join" | "support";
type ActiveTab = "mission" | "mygames";
export type GamesNewsDestination =
  | "account-sharing"
  | "refunds"
  | "maintenance"
  | "chip-charge"
  | "subscription";

export interface DmmLinkRouterDependencies {
  getAdultMode: () => boolean;
  getGames: () => GameItem[];
  translate: (key: string) => string;
  setStatus: (message: string) => void;
  openInternalProduct: (
    productId: string,
    isAdult: boolean,
    title?: string | null,
    image?: string | null,
    floor?: string | null,
  ) => void;
  triggerLaunch: (game: GameItem) => Promise<void>;
  setActiveTab: (tab: ActiveTab) => void;
  setAdultMode: (adult: boolean) => void;
  showMissionModal: () => void;
  setAuthCodeInput: (code: string) => void;
  submitAuthCode: () => Promise<void>;
  openDownloadModalForGame: (game: GameItem) => Promise<void>;
  openBrowserGameWindow: (
    url: string,
    title?: string | null,
    productId?: string | null,
  ) => Promise<void>;
  launchExternalUrl: (url: string) => Promise<void>;
}

const subscriptionOrigins = {
  general: "https://dlsoft.dmm.com",
  adult: "https://dlsoft.dmm.co.jp",
} as const;

export function storeHost(adult: boolean): string {
  return adult ? "https://games.dmm.co.jp" : "https://games.dmm.com";
}

export function gamesNewsUrl(adult: boolean, destination: GamesNewsDestination): string {
  const domain = adult ? "co.jp" : "com";
  switch (destination) {
    case "account-sharing":
      return `https://terms.dmm.${domain}/rmt/`;
    case "refunds":
      return `https://www.dmm.${domain}/netgame/official/app_credit/notice.html`;
    case "maintenance":
      return `${storeHost(adult)}/news/my`;
    case "chip-charge":
      return `https://www.dmm.${domain}/netgame/lp/-/chip/`;
    case "subscription":
      return `https://subscription.games.dmm.${domain}`;
  }
}

export function subscriptionUrl(adult: boolean, page: SubscriptionPage = "top"): string {
  if (page === "support") return "https://support.dmm.com/subsc";
  const origin = adult ? subscriptionOrigins.adult : subscriptionOrigins.general;
  switch (page) {
    case "titles":
      return `${origin}/subsc/li/`;
    case "join":
      return `${origin}/subsc/course-select/`;
    default:
      return `${origin}/subsc/`;
  }
}

function rewriteSubscriptionLink(link: string, adult: boolean): string | null {
  const match = link.match(
    /^(?:https?:\/\/(?:www\.)?games\.dmm\.(com|co\.jp))?\/subsc(?:\/([^?#]*))?/i,
  );
  if (!match) return null;
  const serviceAdult = match[1] ? match[1].toLowerCase() === "co.jp" : adult;
  const path = (match[2] ?? "").replace(/\/+$/, "");
  if (!path) return subscriptionUrl(serviceAdult);
  if (path === "course-select") return subscriptionUrl(serviceAdult, "join");
  if (path === "li" || path === "mygame") return subscriptionUrl(serviceAdult, "titles");
  if (path.startsWith("detail/")) {
    const origin = serviceAdult ? subscriptionOrigins.adult : subscriptionOrigins.general;
    return `${origin}/subsc/${path}/`;
  }
  return subscriptionUrl(serviceAdult);
}

export function createDmmLinkRouter(deps: DmmLinkRouterDependencies) {
  function openDmmLink(raw: string | null, title?: string | null, image?: string | null): void {
    const link = (raw || "").trim();
    if (!link) return;

    if (link.startsWith("dmmgameplayer://")) {
      const rest = link.slice("dmmgameplayer://".length);
      const wrapped = rest.match(/^open\/notification\/url\?value=(.*)$/);
      if (wrapped) {
        openDmmLink(decodeURIComponent(wrapped[1]), title, image);
        return;
      }
      const detail = rest.match(/^detail\/([^/]+)\/(general|adult)\/([^/?#]+)/);
      if (detail) {
        deps.openInternalProduct(detail[3], detail[2] === "adult", title, image, detail[1]);
        return;
      }
      const play = rest.match(/^play\/([^/]+)\/([^/?#]+)/);
      if (play) {
        const game = deps
          .getGames()
          .find((item) => item.product_id.toLowerCase() === play[2].toLowerCase());
        if (game) {
          void deps.triggerLaunch(game);
          return;
        }
      }
      if (rest.startsWith("view/page/mission/list")) {
        deps.setActiveTab("mission");
        return;
      }
      deps.setStatus(deps.translate("this_link_can_t_be"));
      return;
    }

    const internal = link.match(
      /\/detail\/app-gameplayer\.dmm\.(com|co\.jp)\/([^/?#]+)\/([^/?#]+)/i,
    );
    if (internal) {
      deps.openInternalProduct(
        internal[3],
        internal[1].toLowerCase() === "co.jp" || internal[2].toLowerCase() === "adult",
        title,
        image,
        internal[2],
      );
      return;
    }

    if (/^https?:\/\//i.test(link)) {
      const subscription = rewriteSubscriptionLink(link, deps.getAdultMode());
      if (subscription) {
        void deps.launchExternalUrl(subscription);
        return;
      }
      if (/(?:pc-play\.games\.dmm\.(?:com|co\.jp)|www\.dmm\.(?:com|co\.jp)\/netgame_s\/)/i.test(link)) {
        void deps.openBrowserGameWindow(link, title);
      } else {
        void deps.launchExternalUrl(link);
      }
      return;
    }

    if (link.startsWith("/")) {
      const subscription = rewriteSubscriptionLink(link, deps.getAdultMode());
      if (subscription) {
        void deps.launchExternalUrl(subscription);
        return;
      }
      void deps.launchExternalUrl(`${storeHost(link.includes("/adult/"))}${link}`);
      return;
    }

    if (/^[a-z0-9_]+$/i.test(link)) {
      deps.openInternalProduct(link, deps.getAdultMode(), title, image);
      return;
    }

    deps.setStatus(deps.translate("couldn_t_resolve_the_link"));
  }

  async function handleUriScheme(parsed: ParsedDmmUri): Promise<void> {
    if (parsed.action === "open_url" && parsed.target_url) {
      await openExternalUrl(parsed.target_url);
      return;
    }

    if (parsed.action === "login") {
      if (parsed.auth_code) {
        deps.setAuthCodeInput(parsed.auth_code);
        await deps.submitAuthCode();
      }
      return;
    }

    if (parsed.action === "mission") {
      deps.showMissionModal();
      return;
    }

    if (parsed.is_adult !== deps.getAdultMode()) {
      deps.setAdultMode(parsed.is_adult);
    }
    deps.setActiveTab("mygames");

    if (parsed.product_id) {
      const targetId = parsed.product_id.toLowerCase();
      const found = deps
        .getGames()
        .find((game) => game.product_id.toLowerCase() === targetId);
      if (found) {
        if (parsed.action === "play") {
          await deps.triggerLaunch(found);
        } else {
          void deps.openDownloadModalForGame(found);
        }
      } else if (parsed.action === "detail") {
        deps.openInternalProduct(parsed.product_id, parsed.is_adult);
      }
    }
  }

  async function openExternalUrl(url: string | null): Promise<void> {
    openDmmLink(url);
  }

  function handleBannerNavigation(
    linkUrl: string | null,
    title?: string | null,
    image?: string | null,
  ): void {
    openDmmLink(linkUrl, title, image);
  }

  return { openDmmLink, openExternalUrl, handleBannerNavigation, handleUriScheme };
}
