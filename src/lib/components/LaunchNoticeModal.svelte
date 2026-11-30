<script lang="ts">
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { t } from "#lib/i18n.svelte";
  import { modalLayer, modalZ } from "#lib/modal-stack.svelte";
  import type { GenericBanner } from "#lib/types.js";

  interface Props {
    notice: GenericBanner;
    onClose: () => void;
    onFollow: (url: string | null | undefined) => void;
  }

  let { notice, onClose, onFollow }: Props = $props();
</script>

<div
  class="dmm-modal-backdrop launch-notice-backdrop"
  use:modalLayer={"launchNotice"}
  style="z-index: {modalZ('launchNotice')}"
>
  <div class="dmm-download-dialog launch-notice-dialog">
    <div class="dialog-header">
      <span class="dialog-title">{t("notice")}</span>
      <Button variant="icon" onclick={onClose}>
        <Icon name="close" label={t("close")} />
      </Button>
    </div>
    <div class="dialog-body launch-notice-body">
      {#if notice.transition?.src}
        <button
          type="button"
          class="launch-notice-image"
          onclick={() => onFollow(notice.transition?.link_page?.url)}
        >
          <img src={notice.transition.src} alt={notice.transition.alt ?? ""} />
        </button>
      {/if}
      {#if notice.button?.text}
        <button
          type="button"
          class="launch-notice-cta"
          onclick={() => onFollow(notice.button?.url)}
        >
          {notice.button.text}
        </button>
      {/if}
      {#if notice.terms?.text}
        <button
          type="button"
          class="launch-notice-terms"
          onclick={() => onFollow(notice.terms?.url)}
        >
          {notice.terms.text}
        </button>
      {/if}
    </div>
  </div>
</div>

<style>
  .launch-notice-dialog {
    width: 520px;
  }

  .launch-notice-body {
    align-items: center;
    gap: 10px;
  }

  .launch-notice-image {
    padding: 0;
    border: none;
    background: transparent;
    cursor: pointer;
    display: block;
    width: 100%;
  }

  .launch-notice-image img {
    display: block;
    width: 100%;
    border-radius: 4px;
  }

  .launch-notice-cta {
    min-width: 220px;
    padding: 10px 24px;
    border: none;
    border-radius: var(--dmm-control-radius);
    background-color: var(--dmm-action-bg);
    color: var(--dmm-action-text);
    font-size: 13px;
    font-weight: bold;
    cursor: pointer;
  }

  .launch-notice-cta:hover {
    background-color: var(--dmm-action-hover);
  }

  .launch-notice-terms {
    background: none;
    border: none;
    padding: 0;
    color: var(--dmm-blue-text);
    font-size: 11.5px;
    text-decoration: underline;
    cursor: pointer;
  }
</style>
