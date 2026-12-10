<script lang="ts">
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n.svelte";

  let { message, onDismiss }: { message: string; onDismiss: () => void } = $props();
</script>

{#if message}
  <div class="global-status-toast" role="status">
    <span class="global-status-text">{message}</span>
    <button
      type="button"
      class="global-status-close"
      aria-label={t("close")}
      title={t("close")}
      onclick={onDismiss}
    >
      <Icon name="close" label={t("close")} />
    </button>
  </div>
{/if}

<style>
  .global-status-toast {
    position: fixed;
    bottom: 20px;
    left: 20px;
    display: flex;
    align-items: center;
    gap: 10px;
    background-color: var(--dmm-chrome-bg);
    color: var(--dmm-chrome-text);
    padding: 8px 10px 8px 16px;
    border-radius: 4px;
    font-size: 12px;
    max-width: min(520px, calc(100vw - 40px));
    z-index: 150;
  }

  .global-status-text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .global-status-close {
    flex-shrink: 0;
    width: 18px;
    height: 18px;
    display: flex;
    align-items: center;
    justify-content: center;
    border: none;
    border-radius: 3px;
    background: transparent;
    color: var(--dmm-chrome-text-muted);
    font-size: 11px;
    line-height: 1;
    cursor: pointer;
  }

  .global-status-close:hover {
    background-color: var(--dmm-chrome-hover);
    color: var(--dmm-chrome-text);
  }
</style>
