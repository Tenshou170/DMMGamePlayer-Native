import { api, formatApiError } from "../api.js";
import { t } from "../i18n.svelte";
import type { NotificationConfig, NotificationItem } from "../types.js";

export interface NotificationControllerDeps {
  getAccessToken: () => string | null;
  setStatus: (message: string) => void;
}

/** Live notification feed and notification settings shared by the bell, modal, and settings. */
export class NotificationsController {
  items = $state<NotificationItem[]>([]);
  loading = $state(false);
  error = $state<string | null>(null);
  config = $state<NotificationConfig | null>(null);
  configLoading = $state(false);
  configError = $state<string | null>(null);
  unread = $derived(this.items.filter((item) => !item.is_read).length);

  #deps: NotificationControllerDeps;

  constructor(deps: NotificationControllerDeps) {
    this.#deps = deps;
  }

  reset() {
    this.items = [];
    this.error = null;
  }

  /** Merge entries pushed by the backend watcher, keeping newest-first order. */
  mergeIncoming(incoming: NotificationItem[]) {
    if (incoming.length === 0) return;
    const ids = new Set(incoming.map((item) => item.id));
    this.items = [...incoming, ...this.items.filter((item) => !ids.has(item.id))];
  }

  async load() {
    // The feed needs the service_token from /v5/userinfo, so a signed-out launcher has no
    // notifications to show — that is an empty state, not a request failure to report.
    if (!this.#deps.getAccessToken()) {
      this.items = [];
      this.error = null;
      this.loading = false;
      return;
    }
    // A refresh keeps the feed that is already on screen; only an empty one needs “loading”.
    this.loading = this.items.length === 0;
    this.error = null;
    try {
      this.items = await api.getNotifications();
    } catch (e) {
      console.error("Error loading notifications:", e);
      // The last successful feed stays on screen, so a failed refresh reports itself without
      // rewriting the rows or the badge.
      this.error = formatApiError(e);
    } finally {
      this.loading = false;
    }
  }

  async loadConfig() {
    if (!this.#deps.getAccessToken()) {
      this.config = null;
      this.configError = null;
      return;
    }
    this.configLoading = true;
    this.configError = null;
    try {
      this.config = await api.getNotificationConfig();
    } catch (e) {
      this.configError = formatApiError(e);
    } finally {
      this.configLoading = false;
    }
  }

  async allowAllGenres() {
    this.configLoading = true;
    this.configError = null;
    try {
      await api.allowAllNotifications();
      await this.loadConfig();
      this.#deps.setStatus(t("notification_settings_updated"));
    } catch (e) {
      this.configError = formatApiError(e);
    } finally {
      this.configLoading = false;
    }
  }

  async updatePreference(item: NotificationConfig["items"][number], allowed: number) {
    this.configLoading = true;
    this.configError = null;
    try {
      await api.updateNotificationConfig(item.genre, allowed);
      this.config = await api.getNotificationConfig();
      this.#deps.setStatus(t("notification_settings_updated"));
    } catch (e) {
      this.configError = formatApiError(e);
    } finally {
      this.configLoading = false;
    }
  }

  /**
   * Mark one notification read on DMM, then mirror it locally.
   *
   * `/updateUserNotification` reports acceptance per id, so an entry only flips to read when the
   * service actually took it: a refused or failed call keeps it unread, which keeps the badge and
   * the 未読 count honest instead of claiming DMM agreed.
   */
  async markRead(id: number) {
    try {
      const marked = await api.markNotificationsRead([id]);
      if (marked === 0) {
        this.#deps.setStatus(t("could_not_mark_as_read"));
        return;
      }
    } catch (e) {
      console.error("Failed to mark notification read:", e);
      this.#deps.setStatus(t("could_not_mark_as_read"));
      return;
    }
    this.items = this.items.map((item) => (item.id === id ? { ...item, is_read: true } : item));
  }

  async markAllRead(ids: number[]) {
    const unreadIds = ids.filter((id) =>
      this.items.some((item) => item.id === id && !item.is_read)
    );
    if (unreadIds.length === 0) return;
    try {
      const marked = await api.markNotificationsRead(unreadIds);
      if (marked !== unreadIds.length) {
        await this.load();
        this.#deps.setStatus(
          marked > 0
            ? t("notifications_marked_read_partial", {
                count: marked,
                total: unreadIds.length,
              })
            : t("could_not_mark_as_read")
        );
        return;
      }
      const markedIds = new Set(unreadIds);
      this.items = this.items.map((item) =>
        markedIds.has(item.id) ? { ...item, is_read: true } : item
      );
      this.#deps.setStatus(t("all_notifications_marked_read"));
    } catch (e) {
      console.error("Failed to mark all notifications read:", e);
      await this.load();
      this.#deps.setStatus(formatApiError(e));
    }
  }
}
