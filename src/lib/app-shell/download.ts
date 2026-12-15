import type { DownloadProgress } from "../types.js";

export type DownloadTask = DownloadProgress & {
  queued?: boolean;
  /** The run ended with an error; the row stays until 再試行 or 閉じる. */
  failed?: boolean;
  /** The install finished; the row lingers with 起動 / フォルダを開く. */
  completed?: boolean;
  /** `/v5/launch` needs the same `game_type` the install used. */
  game_type?: string;
};

/** What 再試行 restarts: the exact options the install was originally started with. */
export type DownloadOptions = {
  gameType: string;
  installPathOverride: string | null;
  createShortcut: boolean;
  addToMenu: boolean;
  launchAfter: boolean;
};

export function formatBytes(bytes: number): string {
  if (!bytes || bytes <= 0) return "0 MB";
  const mb = bytes / (1024 * 1024);
  if (mb >= 1000) {
    return `${(mb / 1024).toFixed(2)} GB`;
  }
  return `${mb.toFixed(1)} MB`;
}

/** Remaining time from the live speed, as H:MM:SS (locale-neutral). */
export function etaLabel(task: DownloadTask): string {
  if (task.queued || task.is_paused || task.speed_mbps <= 0) return "";
  if (task.total_bytes <= task.downloaded_bytes) return "";
  const seconds = Math.round(
    (task.total_bytes - task.downloaded_bytes) / (task.speed_mbps * 1_000_000)
  );
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const rest = seconds % 60;
  if (hours > 0) {
    return `${hours}:${minutes.toString().padStart(2, "0")}:${rest.toString().padStart(2, "0")}`;
  }
  return `${minutes}:${rest.toString().padStart(2, "0")}`;
}
