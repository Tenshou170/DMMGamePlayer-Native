<script lang="ts">
  import { t } from "#lib/i18n.svelte";
  import type { GameAgreement, GameItem } from "#lib/types.js";
  import { sanitizeHtml } from "#lib/html.js";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { modalLayer } from "#lib/modal-stack.svelte";

  let {
    zIndex,
    game,
    installPath = $bindable(""),
    needsClaim,
    agreementsLoading,
    agreementsError,
    agreements,
    agreementsOpen = $bindable(false),
    agreementAccepted = $bindable(false),
    launchAfter = $bindable(false),
    createShortcut = $bindable(false),
    addToMenu = $bindable(false),
    onClose,
    onBrowseInstallDir,
    onExecuteDownload,
  }: {
    zIndex: number;
    game: GameItem;
    installPath: string;
    needsClaim: boolean;
    agreementsLoading: boolean;
    agreementsError: string | null;
    agreements: GameAgreement[];
    agreementsOpen: boolean;
    agreementAccepted: boolean;
    launchAfter: boolean;
    createShortcut: boolean;
    addToMenu: boolean;
    onClose: () => void;
    onBrowseInstallDir: () => void;
    onExecuteDownload: () => void;
  } = $props();
</script>

<div
  class="dmm-modal-backdrop"
  use:modalLayer={"download"}
  role="dialog"
  aria-modal="true"
  style="z-index: {zIndex}"
>
  <div class="dmm-download-dialog">
    <div class="dialog-header">
      <span class="dialog-title">{t("downloads")}</span>
      <Button variant="icon" onclick={onClose}>
        <Icon name="close" label={t("close")} />
      </Button>
    </div>

    <div class="dialog-body">
      <div class="download-target-prompt">
        {t("download_2", { title: game.title })}
      </div>

      <div class="install-path-group">
        <input type="text" class="path-input-box" bind:value={installPath} />
        <Button variant="secondary" onclick={onBrowseInstallDir}>
          {t("browse")}
        </Button>
      </div>

      <div class="notices-box">
        {#if needsClaim}
          <p>{t("free_titles_are_added_to")}</p>
        {/if}
        <p>{t("some_games_extract_files_or")}</p>
        <p>{t("required_software_may_be_installed")}</p>
      </div>

      {#if agreementsLoading}
        <p class="agreement-loading">{t("loading_terms_of_use")}</p>
      {:else if agreementsError}
        <p class="agreement-error">{agreementsError}</p>
      {:else if agreements.length > 0}
        <div class="agreement-block">
          <div class="agreement-head">
            <span class="agreement-heading">{t("terms_of_use")}</span>
            <Button
              variant="link"
              size="sm"
              onclick={() => (agreementsOpen = !agreementsOpen)}
            >
              {agreementsOpen ? t("close") : t("show_full_text")}
            </Button>
          </div>
          {#each agreements as agreement (agreement.id)}
            <div class="agreement-item">
              <div class="agreement-title">{agreement.title}</div>
              {#if agreementsOpen}
                <!-- The API returns the EULA as HTML (official client renders
                     `termsOfUseHTML` the same way), so `{@html}` is the intended shape —
                     scrubbed first, like every other API-supplied body. -->
                <div class="agreement-text">{@html sanitizeHtml(agreement.agreement)}</div>
              {/if}
            </div>
          {/each}
          <label class="dialog-check-lbl">
            <input type="checkbox" bind:checked={agreementAccepted} />
            <span>{t("i_agree_to_the_terms")}</span>
          </label>
        </div>
      {/if}

      <div class="download-options-list">
        <label class="dialog-check-lbl">
          <input type="checkbox" bind:checked={launchAfter} />
          <span>{t("launch_the_game_after_download")}</span>
        </label>
        <label class="dialog-check-lbl">
          <input type="checkbox" bind:checked={createShortcut} />
          <span>{t("create_a_desktop_shortcut")}</span>
        </label>
        <label class="dialog-check-lbl">
          <input type="checkbox" bind:checked={addToMenu} />
          <span>{t("add_to_application_menu")}</span>
        </label>
        {#if createShortcut || addToMenu}
          <p class="download-option-hint">
            {t("launch_the_game_straight_from")}
          </p>
        {/if}
      </div>
    </div>

    <div class="dialog-footer">
      <Button variant="secondary" onclick={onClose}>
        {t("cancel_2")}
      </Button>
      <Button
        variant="primary"
        size="lg"
        onclick={onExecuteDownload}
        disabled={agreementsLoading || (agreements.length > 0 && !agreementAccepted)}
      >
        {t("download_3")}
      </Button>
    </div>
  </div>
</div>

<style>
  .download-target-prompt {
    font-size: 13px;
    color: var(--dmm-text-main);
  }

  .install-path-group {
    display: flex;
    gap: 8px;
  }

  .path-input-box {
    flex: 1;
    height: var(--dmm-control-h);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-control-radius);
    padding: 0 10px;
    font-size: 12px;
  }

  .download-options-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-top: 4px;
  }

  .download-option-hint {
    margin: 0 0 0 24px;
    font-size: 12px;
    color: var(--dmm-text-muted);
  }

  .agreement-block {
    border: 1px solid var(--dmm-gray-border);
    border-radius: 4px;
    padding: 8px 10px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 11px;
  }

  .agreement-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
  }

  .agreement-heading {
    font-size: 12px;
    font-weight: bold;
    color: var(--dmm-text-main);
  }

  .agreement-item {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .agreement-title {
    color: var(--dmm-text-main);
  }

  .agreement-text {
    max-height: 140px;
    overflow-y: auto;
    word-break: break-word;
    font-size: 11px;
    line-height: 1.5;
    color: var(--dmm-text-muted);
    background-color: var(--dmm-surface-muted);
    border-radius: 4px;
    padding: 8px;
  }

  .agreement-text :global(h1),
  .agreement-text :global(h2),
  .agreement-text :global(h3) {
    font-size: 12px;
    margin: 6px 0;
  }

  .agreement-text :global(p) {
    margin: 4px 0;
  }

  .agreement-text :global(a) {
    color: var(--dmm-blue-text);
    word-break: break-all;
  }

</style>
