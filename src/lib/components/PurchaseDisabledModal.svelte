<script lang="ts">
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { t } from "#lib/i18n.svelte";
  import { storeHost } from "#lib/dmm-link-router.js";
  import { modalLayer } from "#lib/modal-stack.svelte";
  import type { PurchaseModalContext } from "#lib/app-shell/links.js";

  let {
    context,
    zIndex,
    onClose,
    onOpenExternal,
  }: {
    context: PurchaseModalContext;
    zIndex: number;
    onClose: () => void;
    onOpenExternal: (url: string) => void;
  } = $props();
</script>

<div class="dmm-modal-backdrop" use:modalLayer={"purchaseDisabled"} style="z-index: {zIndex}">
  <div
    class="dmm-download-dialog"
    role="dialog"
    aria-modal="true"
    aria-labelledby="purchase-disabled-title"
    style="width: min(460px, 92vw)"
  >
    <div class="dialog-header">
      <span class="dialog-title" id="purchase-disabled-title">{t("purchase_disabled_title")}</span>
      <Button variant="icon" onclick={onClose}>
        <Icon name="close" label={t("close")} />
      </Button>
    </div>
    <div class="dialog-body">
      {#if context.title}
        <p class="download-target-prompt">
          <strong>{t("purchase_disabled_item", { title: context.title })}</strong>
        </p>
      {/if}
      <div class="notices-box">
        <p>{t("purchase_disabled_body")}</p>
      </div>
      <Button
        variant="primary"
        fullWidth
        onclick={() => {
          const adult = !!context.isAdult;
          onClose();
          onOpenExternal(`${storeHost(adult)}/`);
        }}
      >
        {t("open_dmm_store_site")}
      </Button>
    </div>
    <div class="dialog-footer">
      <Button variant="secondary" onclick={onClose}>
        {t("close")}
      </Button>
      {#if context.url || context.urlPromise}
        <Button
          variant="secondary"
          onclick={async () => {
            const current = context;
            onClose();
            const target = current.urlPromise ? await current.urlPromise : current.url;
            if (target) onOpenExternal(target);
          }}
        >
          {t("open_product_page")}
        </Button>
      {/if}
    </div>
  </div>
</div>
