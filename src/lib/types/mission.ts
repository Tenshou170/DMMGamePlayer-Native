
export interface MissionTermItem {
  title: string | null;
  body: string | null;
}


export interface MissionObjective {
  requested: number;
  achieved: number;
}


export interface MissionReward {
  reward_type: string;
  quantity: number;
  distribution: string | null;
  winners: number | null;
}


export interface MissionHeadline {
  id: string;
  category: string;
  labels: string[];
  title: string;
  description: string | null;
  notes: string | null;
  icon: string | null;
  status: string | null;
  objective: MissionObjective | null;
  reward: MissionReward | null;
  is_button_visible: boolean;
  opened_at: number | null;
  closed_at: number | null;
}


export interface MissionItem {
  id: string;
  labels: string[];
  title: string;
  icon: string | null;
  status: string;
  requested: number;
  achieved: number;
  m_medal: number;
  dmm_point: number;
  gr_point: number;
  expire_at: string | null;
}


export interface MissionUserAction {
  id: string | number;
  action_key: string;
}

export interface MissionRelatedApp {
  title: string;
  icon: string | null;
  link: string | null;
  product_id: string | null;
}

export type MissionRewardType = "mission" | "catalog";

/** Standard mission or step-up catalog detail. */
export interface MissionDetail {
  id: string;
  title: string;
  category: string;
  status: string;
  /** HTML, as returned by the API and rendered by the official client. */
  description: string | null;
  notes: string | null;
  icon: string | null;
  link: string | null;
  action: MissionUserAction | null;
  related_apps: MissionRelatedApp[];
  requested: number;
  achieved: number;
  m_medal: number;
  dmm_point: number;
  gr_point: number;
  expire_at: string | null;
  is_button_visible: boolean;
  is_locked: boolean;
  show_reward_bulk_claim_banner: boolean;
  is_claimable: boolean;
  reward_type: MissionRewardType;
  missions: MissionDetail[];
}

/** What a mission award endpoint granted. */
export interface MissionClaimReward {
  reward_type: string;
  m_medal: number;
  dmm_point: number;
  gr_point: number;
  partially_failed: boolean;
}


export interface MissionCatalogData {
  limited: MissionItem[];
  daily: MissionItem[];
  weekly: MissionItem[];
  monthly: MissionItem[];
  balance_m_medal: number;
  balance_gr_point: number;
  balance_dmm_point: number;
}


export interface MissionProgress {
  all: number;
  completed: number;
}


export interface MissionProgressions {
  all: MissionProgress;
  limited: MissionProgress;
  daily: MissionProgress;
  weekly: MissionProgress;
  monthly: MissionProgress;
}
