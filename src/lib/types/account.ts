
export interface RankTier {
  rank_id: string;
  name: string;
  image_url: string | null;
  required_points: number;
  games_rank_pay_back_points_rate: number;
}


export interface UserRankInfo {
  current_rank: RankTier;
  next_rank: RankTier;
  available_games_rank_point: number;
  season_games_rank_point: number;
  gauge_rank_rate: number;
  current_rank_max_point: number;
  remaining_rank_up_games_rank_point: number;
  text_message: string;
}


export interface UserSession {
  access_token: string | null;
  user_id: string | null;
  nickname: string | null;
  email: string | null;
  games_id: string | null;
  avatar_image_url: string | null;
  point: number | null;
  chip: number | null;
  service_token?: string | null;
  is_store_start_to_adult?: boolean;
  is_profile_registered?: boolean;
  is_allow_banner_popup?: boolean;
  is_allow_background_process?: boolean;
  is_allow_minimize_on_launch?: boolean;
  is_device_authentication_all?: boolean;
}


export interface NotificationItem {
  id: number;
  title: string;
  body: string;
  link: string | null;
  image_url: string | null;
  genre: string | null;
  created_at: string | null;
  is_read: boolean;
}


export interface NotificationConfigItem {
  genre: string;
  label: string;
  filter_type: string;
  allow_type: string;
  message_condition: string | null;
  allowed: number;
  all_setting: number;
  general_setting: number;
}


export interface NotificationConfig {
  items: NotificationConfigItem[];
  has_user_settings: boolean;
}


export interface HardwareInfo {
  id: string;
  name: string;
  is_authenticated: boolean;
  registered_at: string | null;
  ip: string | null;
  place: string | null;
}


export interface HardwareList {
  device_auth_limit_num: number;
  hardwares: HardwareInfo[];
}


export interface StartupInfo {
  top_url: string | null;
  support_url: string | null;
  license_url: string | null;
  point_url: string | null;
  chip_url: string | null;
  password_forget_url: string | null;
  agreement_revision_date: string | null;
}

export interface DocumentAgreementPrompt {
  profile_registration_required: boolean;
  terms_of_use_html: string | null;
  documents: DocumentAgreementDocument[];
}

export interface DocumentAgreementDocument {
  id: string;
  title: string;
  description: string | null;
  terms_html: string;
  sort: number;
}
