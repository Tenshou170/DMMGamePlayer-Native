import { expect, test } from "@playwright/test";
import { gamesNewsUrl, type GamesNewsDestination } from "../src/lib/dmm-link-router.ts";

const destinations: Array<[GamesNewsDestination, string, string]> = [
  [
    "account-sharing",
    "https://terms.dmm.com/rmt/",
    "https://terms.dmm.co.jp/rmt/",
  ],
  [
    "refunds",
    "https://www.dmm.com/netgame/official/app_credit/notice.html",
    "https://www.dmm.co.jp/netgame/official/app_credit/notice.html",
  ],
  ["maintenance", "https://games.dmm.com/news/my", "https://games.dmm.co.jp/news/my"],
  [
    "chip-charge",
    "https://www.dmm.com/netgame/lp/-/chip/",
    "https://www.dmm.co.jp/netgame/lp/-/chip/",
  ],
  [
    "subscription",
    "https://subscription.games.dmm.com",
    "https://subscription.games.dmm.co.jp",
  ],
];

for (const [destination, generalUrl, adultUrl] of destinations) {
  test(`uses official ${destination} URLs for each mode`, () => {
    expect(gamesNewsUrl(false, destination)).toBe(generalUrl);
    expect(gamesNewsUrl(true, destination)).toBe(adultUrl);
  });
}
