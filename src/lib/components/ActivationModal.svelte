<script lang="ts">
  import { t } from "#lib/i18n.svelte";
  import type { ActivationConfirm } from "#lib/types.js";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { modalLayer } from "#lib/modal-stack.svelte";

  let {
    zIndex,
    activationCode = $bindable(""),
    activationConfirm,
    activationBusy,
    activationError,
    activationDone,
    onClose,
    onBack,
    onConfirm,
    onSubmit,
  }: {
    zIndex: number;
    activationCode: string;
    activationConfirm: ActivationConfirm | null;
    activationBusy: boolean;
    activationError: string | null;
    activationDone: boolean;
    onClose: () => void;
    onBack: () => void;
    onConfirm: () => void;
    onSubmit: () => void;
  } = $props();
</script>

<div
  class="dmm-modal-backdrop"
  use:modalLayer={"activation"}
  role="dialog"
  aria-modal="true"
  style="z-index: {zIndex}"
>
  <div class="dmm-download-dialog activation-dialog">
    <div class="dialog-header">
      <span class="dialog-title">{t("activation_code")}</span>
      <Button variant="icon" onclick={onClose}>
        <Icon name="close" label={t("close")} />
      </Button>
    </div>

    <div class="dialog-body">
      {#if activationDone}
        <p class="activation-lead">{t("activation_code_registered")}</p>
        <p class="form-hint">{t("the_product_has_been_added")}</p>
      {:else if activationConfirm}
        <p class="activation-lead">
          {t("the_activation_code_is_valid")}
        </p>
        {#if activationConfirm.products.length > 0}
          <ul class="activation-products">
            {#each activationConfirm.products as product, index (product.product_id ?? index)}
              <li>
                {#if product.image_url}
                  <img src={product.image_url} alt="" loading="lazy" />
                {/if}
                <div>
                  <span class="activation-title">
                    {product.title ?? product.product_id ?? ""}
                  </span>
                  {#if product.title && product.product_id}
                    <span class="activation-id">{product.product_id}</span>
                  {/if}
                </div>
              </li>
            {/each}
          </ul>
        {/if}
      {:else}
        <p class="activation-lead">
          {t("enter_the_activation_code_of")}<br />
          {t("note_once_registered_an_activation")}
        </p>
        <input
          type="text"
          class="activation-input"
          bind:value={activationCode}
          placeholder={t("enter_the_activation_code_here")}
          onkeydown={(event) => {
            if (event.key === "Enter") void onConfirm();
          }}
        />
      {/if}

      {#if activationError}
        <p class="activation-error">{activationError}</p>
      {/if}
    </div>

    <div class="dialog-footer">
      {#if activationDone}
        <Button variant="secondary" onclick={onClose}>
          {t("close")}
        </Button>
      {:else if activationConfirm}
        <Button
          variant="secondary"
          onclick={onBack}
          disabled={activationBusy}
        >
          {t("back")}
        </Button>
        <Button
          variant="primary"
          onclick={onSubmit}
          disabled={activationBusy}
        >
          {t("register")}
        </Button>
      {:else}
        <Button variant="secondary" onclick={onClose}>
          {t("cancel_2")}
        </Button>
        <Button
          variant="primary"
          onclick={onConfirm}
          disabled={activationBusy || !activationCode.trim()}
        >
          {t("check_code")}
        </Button>
      {/if}
    </div>
  </div>
</div>

<style>
  .activation-dialog {
    width: 520px;
  }

  .activation-lead {
    margin: 0;
    font-size: 12px;
    line-height: 1.7;
    color: var(--dmm-text-muted);
  }

  .activation-input {
    width: 100%;
    height: var(--dmm-control-h);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-control-radius);
    padding: 0 10px;
    font-size: 12px;
    outline: none;
  }

  .activation-input:focus {
    border-color: var(--dmm-blue);
  }

  .activation-error {
    margin: 0;
    font-size: 12px;
    color: var(--dmm-danger);
  }

  .activation-products {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--dmm-control-gap);
  }

  .activation-products li {
    display: flex;
    align-items: center;
    gap: 10px;
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-control-radius);
    padding: 8px;
  }

  .activation-products img {
    width: 48px;
    height: 48px;
    object-fit: cover;
    border-radius: 3px;
  }

  .activation-title {
    display: block;
    font-size: 12px;
    font-weight: bold;
  }

  .activation-id {
    display: block;
    font-size: 11px;
    color: var(--dmm-text-muted);
  }
</style>
