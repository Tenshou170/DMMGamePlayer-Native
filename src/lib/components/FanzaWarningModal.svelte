<script lang="ts">
  import Icon from "./Icon.svelte";
  import { t } from "#lib/i18n.svelte";
  import { modalLayer, modalZ } from "#lib/modal-stack.svelte";

  interface Props {
    dontAskAgain: boolean;
    onConfirm: () => void;
    onCancel: () => void;
  }

  let { dontAskAgain = $bindable(), onConfirm, onCancel }: Props = $props();
</script>

<div
  class="dmm-modal-backdrop fanza-warning-backdrop"
  use:modalLayer={"fanza"}
  style="z-index: {modalZ('fanza')}"
>
  <div class="dmm-download-dialog fanza-warning-dialog">
    <div class="fanza-gate-header">
      <button type="button" class="dialog-close-btn fanza-gate-close" onclick={onCancel}>
        <Icon name="close" label={t("close")} />
      </button>
      <span class="fanza-wordmark">FANZA</span>
      <p class="fanza-gate-lead">{t("welcome_to_japan_s_leading")}</p>
      <p class="fanza-gate-sub">
        {t("fanza_track_record")}
      </p>
    </div>
    <div class="fanza-gate-body">
      <p class="fanza-gate-text">
        {t("from_here_on_this_is")}
      </p>
      <p class="fanza-gate-text fanza-gate-hint">
        {t("the_store_and_game_list")}
      </p>
      <p class="fanza-gate-question">{t("are_you_18_or_older")}</p>
      <label class="dialog-check-lbl" style="justify-content: center; margin-bottom: 14px;">
        <input type="checkbox" bind:checked={dontAskAgain} />
        <span>{t("dont_ask_again")}</span>
      </label>
      <div class="fanza-gate-actions">
        <button type="button" class="fanza-gate-yes" onclick={onConfirm}>
          {t("yes")}
        </button>
        <button type="button" class="fanza-gate-no" onclick={onCancel}>
          {t("no")}
        </button>
      </div>
    </div>
  </div>
</div>

<style>
  .fanza-warning-dialog {
    width: 460px;
  }

  .fanza-gate-header {
    position: relative;
    padding: 22px 24px 18px;
    text-align: center;
    background: var(--dmm-fanza-header-bg);
    border-bottom: 1px solid var(--dmm-fanza-header-border);
  }

  .fanza-gate-close {
    position: absolute;
    top: 8px;
    right: 10px;
    color: var(--dmm-fanza-sub);
  }

  .fanza-wordmark {
    font-family: "Noto Sans", "DejaVu Sans", sans-serif;
    font-size: 30px;
    font-weight: 900;
    font-style: italic;
    letter-spacing: 0.5px;
    color: var(--dmm-fanza-wordmark);
  }

  .fanza-gate-lead {
    margin: 10px 0 6px;
    font-size: 15px;
    font-weight: bold;
    color: var(--dmm-fanza-lead);
  }

  .fanza-gate-sub {
    margin: 0;
    font-size: 12px;
    color: var(--dmm-fanza-sub);
  }

  .fanza-gate-body {
    padding: 20px 24px 22px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    text-align: center;
  }

  .fanza-gate-text {
    margin: 0;
    font-size: 12.5px;
    line-height: 1.7;
    color: var(--dmm-text-muted);
  }

  .fanza-gate-hint {
    font-size: 11.5px;
    color: var(--dmm-fanza-sub);
  }

  .fanza-gate-question {
    margin: 8px 0 2px;
    font-size: 16px;
    font-weight: bold;
    color: var(--dmm-fanza-question);
  }

  .fanza-warning-dialog input[type="checkbox"] {
    width: 14px;
    height: 14px;
    accent-color: var(--dmm-fanza-question);
  }

  .fanza-gate-actions {
    display: flex;
    justify-content: center;
    gap: 14px;
    margin-top: 6px;
  }

  .fanza-gate-yes,
  .fanza-gate-no {
    min-width: 168px;
    padding: 12px 20px;
    border-radius: 999px;
    font-size: 15px;
    font-weight: bold;
    cursor: pointer;
  }

  .fanza-gate-yes {
    background: var(--dmm-fanza-wordmark);
    color: var(--dmm-text-inverse);
    border: 1px solid var(--dmm-fanza-wordmark);
  }

  .fanza-gate-yes:hover {
    background: var(--dmm-fanza-yes-hover);
  }

  .fanza-gate-no {
    background: var(--dmm-fanza-no-bg);
    color: var(--dmm-fanza-no-text);
    border: 1px solid var(--dmm-fanza-no-border);
  }

  .fanza-gate-no:hover {
    background: var(--dmm-fanza-no-bg-hover);
  }
</style>
