<script lang="ts">
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import NotificationView from "./NotificationView.svelte";
  import { t } from "#lib/i18n.svelte";
  import { modalLayer, modalZ } from "#lib/modal-stack.svelte";
  import type { NotificationItem } from "#lib/types.js";

  interface Props {
    items: NotificationItem[];
    loading: boolean;
    error: string | null;
    onClose: () => void;
    onReload: () => void;
    onRead: (id: number) => void;
    onReadAll: (ids: number[]) => Promise<void>;
    onOpenLink: (link: string | null, title?: string | null, image?: string | null) => void;
  }

  let {
    items,
    loading,
    error,
    onClose,
    onReload,
    onRead,
    onReadAll,
    onOpenLink,
  }: Props = $props();
</script>

<div
  class="dmm-modal-backdrop"
  use:modalLayer={"notifications"}
  style="z-index: {modalZ('notifications')}"
>
  <div class="dmm-download-dialog notification-modal" role="dialog" aria-modal="true">
    <div class="dialog-header">
      <span class="dialog-title">{t("notifications")}</span>
      <div class="notification-modal-actions">
        <button type="button" class="notification-refresh" onclick={onReload}>
          {t("refresh")}
        </button>
        <Button variant="icon" onclick={onClose}>
          <Icon name="close" label={t("close")} />
        </Button>
      </div>
    </div>
    <div class="notification-modal-body">
      <NotificationView
        embedded
        {items}
        {loading}
        {error}
        {onReload}
        {onRead}
        {onReadAll}
        {onOpenLink}
      />
    </div>
  </div>
</div>

<style>
  .notification-modal {
    width: min(920px, 94vw);
    height: min(760px, 88vh);
  }

  .notification-modal-actions {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .notification-refresh {
    height: var(--dmm-control-h-sm);
    padding: 0 12px;
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-border-strong);
    border-radius: var(--dmm-control-radius);
    color: var(--dmm-text-main);
    font-size: 12px;
    cursor: pointer;
  }

  .notification-refresh:hover {
    background: var(--dmm-surface-sunken);
  }

  .notification-modal-body {
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }
</style>
