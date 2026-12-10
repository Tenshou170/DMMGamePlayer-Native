<script lang="ts">
  import { locale, t } from "#lib/i18n.svelte";
  import Button from "./Button.svelte";
  import type { NotificationItem } from "#lib/types.js";

  /**
   * 通知 as a page instead of the old dialog: the same `/getLogNotification` feed, with room
   * for the whole history, an 未読 filter and a per-entry 既読 action.
   *
   * The list itself is owned by `+page.svelte`, because the 60 s watcher there merges new
   * entries in through `notifications:new`; this component only renders and filters it.
   */
  let {
    items,
    loading,
    error,
    embedded = false,
    onReload,
    onRead,
    onReadAll,
    onOpenLink,
  }: {
    items: NotificationItem[];
    loading: boolean;
    error: string | null;
    /** Rendered inside a dialog: the dialog owns the title and the refresh button. */
    embedded?: boolean;
    onReload: () => void;
    /** Marks one entry read on DMM (`/updateUserNotification`); only ever a user click. */
    onRead: (id: number) => void;
    /** Marks the unread entries read with the same per-id endpoint. */
    onReadAll: (ids: number[]) => Promise<void>;
    onOpenLink: (link: string, title?: string | null, image?: string | null) => void;
  } = $props();

  let filter = $state<"all" | "unread">("all");
  let markAllPending = $state(false);

  let unread = $derived(items.filter((item) => !item.is_read).length);
  let visible = $derived(filter === "unread" ? items.filter((item) => !item.is_read) : items);

  /** `createdAt` arrives as epoch seconds, epoch milliseconds or an ISO stamp. */
  function formatDate(value: string | null): string {
    if (!value) return "";
    const ms = /^\d+$/.test(value) ? Number(value) * (value.length <= 10 ? 1000 : 1) : Date.parse(value);
    if (Number.isNaN(ms)) return value;
    return new Date(ms).toLocaleString(locale(), {
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
    });
  }

  function openEntry(item: NotificationItem) {
    if (!item.link) return;
    // Opening an entry is what marks it read, exactly like the official client.
    if (!item.is_read) onRead(item.id);
    onOpenLink(item.link, item.title, item.image_url);
  }

  async function markAllUnread() {
    if (markAllPending || loading || unread === 0) return;
    markAllPending = true;
    try {
      await onReadAll(items.filter((item) => !item.is_read).map((item) => item.id));
    } finally {
      markAllPending = false;
    }
  }
</script>

<section class="notifications" class:embedded>
  {#if !embedded}
    <header class="page-head">
      <h2 class="page-title">{t("announcements_notifications")}</h2>
      <Button variant="secondary" onclick={onReload}>{t("refresh")}</Button>
    </header>
  {/if}

  <div class="filters" role="group" aria-label={t("notifications")}>
    <button
      type="button"
      class="filter"
      class:active={filter === "all"}
      aria-pressed={filter === "all"}
      onclick={() => (filter = "all")}
    >
      {t("all")} ({items.length})
    </button>
    <button
      type="button"
      class="filter"
      class:active={filter === "unread"}
      aria-pressed={filter === "unread"}
      onclick={() => (filter = "unread")}
    >
      {t("unread")} ({unread})
    </button>
    <div class="mark-all">
      <Button
        variant="link"
        disabled={loading || markAllPending || unread === 0}
        onclick={markAllUnread}
      >
        {t("mark_all_notifications_read")}
      </Button>
    </div>
  </div>

  {#if error}
    <p class="state error">
      {error}
      <Button variant="link" onclick={onReload}>{t("retry")}</Button>
    </p>
  {/if}

  {#if loading}
    <p class="state">{t("loading")}</p>
  {:else if visible.length === 0 && !error}
    <p class="state">
      {filter === "unread" ? t("no_unread_notifications") : t("no_new_notifications")}
    </p>
  {:else}
    <ul class="feed">
      {#each visible as item (item.id)}
        <li class:unread={!item.is_read}>
          {#if item.image_url}
            <img src={item.image_url} alt="" loading="lazy" />
          {/if}
          <div class="content">
            <div class="head">
              <span class="item-title">{item.title}</span>
              <time>{formatDate(item.created_at)}</time>
            </div>
            <p class="body-text">{item.body}</p>
            <div class="meta">
              {#if item.genre}
                <span class="genre">{item.genre}</span>
              {/if}
              {#if !item.is_read}
                <Button variant="link" onclick={() => onRead(item.id)}>
                  {t("mark_as_read")}
                </Button>
              {/if}
              {#if item.link}
                <Button variant="link" onclick={() => openEntry(item)}>
                  {t("open_details")}
                </Button>
              {/if}
            </div>
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  /* The canvas clips overflow, so the page owns its scroller (the official client wraps
     this page in its own ScrollableContent for the same reason). */
  .notifications {
    max-width: 900px;
    height: 100%;
    overflow-y: auto;
    box-sizing: border-box;
    margin: 0 auto;
    padding: 20px 24px calc(32px + var(--download-dock-h, 0px));
  }

  /* Inside the 通知 dialog the feed starts under the dialog header. */
  .notifications.embedded {
    padding: 14px 20px 20px;
  }
  .page-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 12px;
  }
  .page-title {
    font-size: 16px;
    font-weight: 700;
    margin: 0;
  }
  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
    border-bottom: 1px solid var(--dmm-gray-border);
    margin-bottom: 12px;
  }
  .filter {
    height: var(--dmm-control-h-sm);
    padding: 0 14px;
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
    font-size: 12px;
    font-weight: 600;
    color: var(--dmm-text-muted);
    cursor: pointer;
  }
  .filter.active {
    color: var(--dmm-text-main);
    border-bottom-color: var(--dmm-orange);
  }
  .mark-all {
    margin-left: auto;
  }
  .state {
    margin: 12px 0;
    font-size: 13px;
    color: var(--dmm-text-muted);
  }
  .state.error {
    color: var(--dmm-danger);
  }
  .feed {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
  }
  .feed li {
    display: flex;
    gap: 12px;
    padding: 14px 0;
    border-bottom: 1px solid var(--dmm-gray-border);
  }
  .feed li.unread {
    border-left: 3px solid var(--dmm-orange);
    padding-left: 10px;
  }
  .feed img {
    width: 72px;
    height: 72px;
    object-fit: cover;
    border-radius: 4px;
    flex: 0 0 auto;
  }
  .content {
    flex: 1;
    min-width: 0;
  }
  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
  }
  .item-title {
    font-size: 13px;
    font-weight: 700;
  }
  time {
    flex: 0 0 auto;
    font-size: 11px;
    color: var(--dmm-text-muted);
  }
  .body-text {
    margin: 4px 0 8px;
    font-size: 12px;
    line-height: 1.6;
    color: var(--dmm-text-main);
    white-space: pre-wrap;
  }
  .meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  .genre {
    font-size: 11px;
    background: var(--dmm-surface-sunken);
    border-radius: 3px;
    padding: 2px 6px;
    color: var(--dmm-text-muted);
  }
</style>
