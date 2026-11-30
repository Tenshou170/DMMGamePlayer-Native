<script lang="ts">
  import { t } from "#lib/i18n.svelte";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { modalLayer } from "#lib/modal-stack.svelte";

  let {
    zIndex,
    loginUrl,
    authCodeInput = $bindable(""),
    loginError,
    authenticating,
    onClose,
    onOpenExternalUrl,
    onSubmitAuthCode,
  }: {
    zIndex: number;
    loginUrl: string;
    authCodeInput: string;
    loginError: string;
    authenticating: boolean;
    onClose: () => void;
    onOpenExternalUrl: (url: string) => void;
    onSubmitAuthCode: () => void;
  } = $props();
</script>

<div
  class="dmm-modal-backdrop"
  use:modalLayer={"login"}
  role="dialog"
  aria-modal="true"
  style="z-index: {zIndex}"
>
  <div class="dmm-download-dialog">
    <div class="dialog-header">
      <span class="dialog-title">{t("dmm_account_login")}</span>
      <Button variant="icon" onclick={onClose}>
        <Icon name="close" label={t("close")} />
      </Button>
    </div>
    <div class="dialog-body">
      <p class="notices-box">
        {t("complete_sign_in_in_the")}
      </p>
      {#if loginUrl}
        <Button
          variant="primary"
          fullWidth
          onclick={() => onOpenExternalUrl(loginUrl)}
        >
          {t("open_the_login_page")}
        </Button>
      {/if}
      <div class="install-path-group" style="margin-top: 12px;">
        <input
          type="text"
          class="path-input-box"
          placeholder={t("authorization_code_or_redirect_url")}
          bind:value={authCodeInput}
        />
      </div>
      {#if loginError}
        <div style="color: var(--dmm-danger); font-size: 12px; margin-top: 6px;">{loginError}</div>
      {/if}
    </div>
    <div class="dialog-footer">
      <Button variant="secondary" onclick={onClose}>
        {t("cancel_2")}
      </Button>
      <Button
        variant="primary"
        disabled={authenticating}
        aria-busy={authenticating}
        onclick={onSubmitAuthCode}
      >
        {authenticating ? t("authenticating") : t("authenticate")}
      </Button>
    </div>
  </div>
</div>

