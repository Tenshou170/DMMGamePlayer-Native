<script lang="ts">
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n.svelte";

  let {
    title,
    message,
    retryLabel,
    onRetry,
    onOpenExternal,
  }: {
    title: string;
    message: string;
    retryLabel: string;
    onRetry: () => void;
    onOpenExternal?: (url: string) => void;
  } = $props();
</script>

<div
  class="maintenance-overlay"
  role="alertdialog"
  aria-modal="true"
  aria-labelledby="maintenance-title"
  aria-describedby="maintenance-message"
>
  <section class="maintenance-panel">
    <Icon name="warning" size={30} label={title} />
    <h1 id="maintenance-title">{title}</h1>
    <p id="maintenance-message">{message}</p>
    <button type="button" onclick={onRetry}>{retryLabel}</button>
    {#if onOpenExternal}
      <div class="maintenance-links">
        <button
          type="button"
          class="link-btn"
          onclick={() => onOpenExternal("https://games.dmm.com/news/my")}
        >
          {t("maintenance_notice_link")} ↗
        </button>
        <button
          type="button"
          class="link-btn"
          onclick={() => onOpenExternal("https://inquiry.dmm.com/")}
        >
          {t("maintenance_contact_link")} ↗
        </button>
        <button
          type="button"
          class="link-btn"
          onclick={() => onOpenExternal("https://www.dmm.com/")}
        >
          {t("maintenance_services_link")} ↗
        </button>
      </div>
    {/if}
  </section>
</div>

<style>
  .maintenance-overlay {
    position: fixed;
    inset: 0;
    z-index: 20000;
    display: grid;
    place-items: center;
    padding: 24px;
    color-scheme: light dark;
    background: rgb(0 0 0 / 88%);
  }

  .maintenance-panel {
    display: grid;
    justify-items: center;
    gap: 16px;
    width: min(100%, 520px);
    padding: 36px;
    border: 1px solid GrayText;
    border-radius: 12px;
    background: Canvas;
    color: CanvasText;
    text-align: center;
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    font-size: 1.4rem;
  }

  p {
    line-height: 1.6;
  }

  button {
    min-width: 120px;
    padding: 9px 18px;
    border: 1px solid ButtonBorder;
    border-radius: 6px;
    background: ButtonFace;
    color: ButtonText;
    font: inherit;
    cursor: pointer;
  }

  button:focus-visible {
    outline: 2px solid Highlight;
    outline-offset: 2px;
  }

  .maintenance-links {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 10px 16px;
    margin-top: 4px;
  }

  .link-btn {
    min-width: auto;
    padding: 4px 6px;
    border: none;
    background: none;
    color: LinkText;
    font-size: 12px;
    text-decoration: underline;
  }
</style>
