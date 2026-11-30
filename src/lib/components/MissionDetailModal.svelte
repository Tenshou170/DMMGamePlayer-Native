<script lang="ts">
  import { sanitizeHtml } from "#lib/html.js";
  import { t } from "#lib/i18n.svelte";
  import { modalLayer, modalZ } from "#lib/modal-stack.svelte";
  import type { MissionDetail } from "#lib/types.js";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";

  let {
    missionDetail,
    loading,
    error,
    challenging,
    claiming,
    rewardLabel,
    onClose,
    onChallenge,
    onClaim,
    onClaimCurrent,
    onOpenLink,
  }: {
    missionDetail: MissionDetail | null;
    loading: boolean;
    error: string | null;
    challenging: boolean;
    claiming: boolean;
    rewardLabel: string;
    onClose: () => void;
    onChallenge: (target: MissionDetail) => void;
    onClaim: (target: MissionDetail) => void;
    onClaimCurrent: () => void;
    onOpenLink?: (url: string) => void;
  } = $props();

  function handleBodyClick(event: MouseEvent) {
    const target = event.target;
    if (!(target instanceof Element)) return;
    const anchor = target.closest("a[href]");
    if (!anchor) return;
    const href = anchor.getAttribute("href");
    if (!href) return;
    event.preventDefault();
    onOpenLink?.(href);
  }
</script>

{#snippet stepActions(target: MissionDetail)}
  {#if target.is_button_visible && target.link}
    <Button
      variant="link"
      size="sm"
      disabled={challenging}
      onclick={() => onChallenge(target)}
    >
      {t("mission_challenge")}
    </Button>
  {/if}
  {#if target.is_claimable}
    <Button
      variant="link"
      size="sm"
      disabled={claiming}
      onclick={() => onClaim(target)}
    >
      {claiming ? t("claiming") : t("claim")}
    </Button>
  {/if}
{/snippet}

<div
  class="dmm-modal-backdrop"
  use:modalLayer={"missionDetail"}
  role="dialog"
  aria-modal="true"
  style="z-index: {modalZ('missionDetail')}"
>
  <div class="dmm-download-dialog mission-detail-dialog">
    <div class="dialog-header">
      <span class="dialog-title">{t("mission_details")}</span>
      <Button variant="icon" onclick={onClose}>
        <Icon name="close" label={t("close")} />
      </Button>
    </div>

    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="dialog-body" onclick={handleBodyClick}>
      {#if loading}
        <p class="agreement-loading">{t("loading_2")}</p>
      {:else if missionDetail}
        <div class="mission-detail-head">
          {#if missionDetail.icon}
            <img src={missionDetail.icon} alt="" class="mission-detail-icon" />
          {/if}
          <div class="mission-detail-heading">
            <div class="mission-detail-title">{missionDetail.title}</div>
            <div class="mission-detail-meta">
              <span>{t("progress")}: {missionDetail.achieved}/{missionDetail.requested}</span>
              {#if missionDetail.expire_at}
                <span>{t("mission_deadline", { date: missionDetail.expire_at })}</span>
              {/if}
            </div>
          </div>
        </div>

        <div class="notices-box">
          <p>{t("reward")}: {rewardLabel}</p>
        </div>

        {#if missionDetail.description}
          <div class="mission-detail-html">{@html sanitizeHtml(missionDetail.description)}</div>
        {/if}
        {#if missionDetail.notes}
          <div class="mission-detail-html mission-detail-notes">
            {@html sanitizeHtml(missionDetail.notes)}
          </div>
        {/if}

        {#if missionDetail.missions?.length}
          <div class="mission-step-list">
            {#each missionDetail.missions as step}
              <section class="mission-step">
                <div class="mission-step-head">
                  <strong>{step.title}</strong>
                  {#if step.requested > 0}
                    <span>{step.achieved}/{step.requested}</span>
                  {/if}
                  {@render stepActions(step)}
                </div>
                {#if step.notes}
                  <div class="mission-detail-html">{@html sanitizeHtml(step.notes)}</div>
                {/if}
                {#if step.missions?.length}
                  <ul>
                    {#each step.missions as leaf}
                      <li>
                        <span>{leaf.title}</span>
                        {#if leaf.requested > 0}
                          <span class="mission-leaf-progress">{leaf.achieved}/{leaf.requested}</span>
                        {/if}
                        {@render stepActions(leaf)}
                      </li>
                      {#if leaf.missions?.length}
                        {#each leaf.missions as deepLeaf}
                          <li class="mission-leaf-deep">
                            <span>{deepLeaf.title}</span>
                            {#if deepLeaf.requested > 0}
                              <span class="mission-leaf-progress">
                                {deepLeaf.achieved}/{deepLeaf.requested}
                              </span>
                            {/if}
                            {@render stepActions(deepLeaf)}
                          </li>
                        {/each}
                      {/if}
                    {/each}
                  </ul>
                {/if}
              </section>
            {/each}
          </div>
        {/if}

        {#if error}
          <p class="agreement-error">{error}</p>
        {/if}
      {:else if error}
        <p class="agreement-error">{error}</p>
      {/if}
    </div>

    <div class="dialog-footer">
      <Button variant="secondary" onclick={onClose}>
        {t("close")}
      </Button>
      {#if missionDetail && missionDetail.is_button_visible && missionDetail.link}
        <Button
          variant="primary"
          disabled={challenging}
          onclick={() => missionDetail && onChallenge(missionDetail)}
        >
          {t("mission_challenge")}
        </Button>
      {/if}
      {#if missionDetail?.is_claimable}
        <Button variant="primary" disabled={claiming} onclick={onClaimCurrent}>
          {claiming ? t("claiming") : t("claim")}
        </Button>
      {/if}
    </div>
  </div>
</div>

<style>
  .mission-detail-dialog {
    width: 560px;
  }

  .mission-detail-head {
    display: flex;
    align-items: flex-start;
    gap: 12px;
  }

  .mission-detail-icon {
    width: 56px;
    height: 56px;
    border-radius: 4px;
    object-fit: cover;
    flex: none;
  }

  .mission-detail-heading {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .mission-detail-title {
    font-size: 13px;
    font-weight: bold;
    color: var(--dmm-text-main);
  }

  .mission-detail-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    font-size: 11px;
    color: var(--dmm-text-muted);
  }

  .mission-detail-html {
    max-height: 240px;
    overflow-y: auto;
    font-size: 11px;
    line-height: 1.6;
    color: var(--dmm-text-muted);
    background-color: var(--dmm-surface-muted);
    border-radius: 4px;
    padding: 8px 10px;
    word-break: break-word;
  }

  .mission-detail-html :global(p) {
    margin: 4px 0;
  }

  .mission-detail-html :global(a) {
    color: var(--dmm-blue-text);
    text-decoration: underline;
  }

  .mission-detail-notes {
    background-color: var(--dmm-warn-bg);
    color: var(--dmm-warn-text);
  }

  .mission-step-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .mission-step {
    border: 1px solid var(--dmm-gray-border);
    border-radius: 4px;
    padding: 8px 10px;
  }

  .mission-step-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-size: 12px;
  }

  .mission-step-head > strong {
    flex: 1 1 180px;
    min-width: 0;
  }

  .mission-step ul {
    margin: 8px 0 0;
    padding-left: 18px;
    font-size: 11px;
  }

  .mission-step li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin: 4px 0;
  }

  .mission-step li > span:first-child {
    flex: 1 1 140px;
    min-width: 0;
  }

  .mission-leaf-deep {
    margin-left: 10px !important;
  }

  .mission-leaf-progress {
    color: var(--dmm-text-muted);
    white-space: nowrap;
  }
</style>
