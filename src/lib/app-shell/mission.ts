import type { Translator } from "./context-menu.js";
import type { MissionCatalogData, MissionClaimReward } from "../types.js";

export function missionUrl(isAdult: boolean, path: "/medal/" | "/medal/history/"): string {
  const host = isAdult ? "https://mission.games.dmm.co.jp" : "https://mission.games.dmm.com";
  return `${host}${path}`;
}

export function missionProfileRegistrationUrl(isAdult: boolean): string {
  const host = isAdult ? "https://personal.games.dmm.co.jp" : "https://personal.games.dmm.com";
  return `${host}/profile/regist/`;
}

export function supportUrl(): string {
  // `/v5/startup` advertises app-gameplayer.dmm.com/help, which answers 403 to browsers;
  // the public help centre is the only usable destination.
  return "https://support.dmm.com/";
}

/** The sheet and claim-result notification share this localized wording. */
export function missionRewardLabel(
  reward: { m_medal: number; dmm_point: number; gr_point: number },
  t: Translator
): string {
  const parts: string[] = [];
  if (reward.m_medal) {
    parts.push(t("mission_medal_amount", { amount: reward.m_medal }));
  }
  if (reward.dmm_point) {
    parts.push(t("mission_dmm_point_amount", { amount: reward.dmm_point }));
  }
  if (reward.gr_point) {
    parts.push(t("mission_gr_point_amount", { amount: reward.gr_point }));
  }
  return parts.join(" / ") || t("none");
}

export function missionRewardStatus(reward: MissionClaimReward, t: Translator): string {
  return t(reward.partially_failed ? "mission_rewards_partially_received" : "reward_received", {
    reward: missionRewardLabel(reward, t),
  });
}

/** True when any mission in the current catalog can be claimed. */
export function hasClaimableMission(missionData: MissionCatalogData | null): boolean {
  if (!missionData) return false;
  return [
    ...missionData.limited,
    ...missionData.daily,
    ...missionData.weekly,
    ...missionData.monthly,
  ].some((mission) => mission.status === "achieved");
}
