<script lang="ts">
  import { sanitizeHtml } from "#lib/html.js";
  import { t } from "#lib/i18n.svelte";
  import { modalLayer, modalZ } from "#lib/modal-stack.svelte";
  import type { MissionDetail } from "#lib/types.js";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import MissionRelatedApps from "./MissionRelatedApps.svelte";
  import MissionStepTree from "./MissionStepTree.svelte";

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
    onOpenDetails,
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
    onOpenDetails: (target: MissionDetail) => void;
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

  function statusLabel(status: string): string {
    switch (status.trim().toLowerCase()) {
      case "achieved":
        return t("mission_reward_available");
      case "completed":
      case "complete":
        return t("mission_completed");
      case "preparation":
      case "locked":
        return t("mission_locked");
      case "challenge":
        return t("mission_challenge_available");
      default:
        return t("mission_in_progress");
    }
  }
</script>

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
              <span>{missionDetail.is_locked ? t("mission_locked") : statusLabel(missionDetail.status)}</span>
              {#if missionDetail.expire_at}
                <span>{t("mission_deadline", { date: missionDetail.expire_at })}</span>
              {/if}
            </div>
          </div>
        </div>

        <div class="notices-box">
          <p>{t("reward")}: {rewardLabel}</p>
        </div>

        <MissionRelatedApps
          apps={missionDetail.related_apps}
          onOpenLink={(url) => onOpenLink?.(url)}
        />

        {#if missionDetail.is_locked}
          <div class="mission-detail-lock-notice" role="note">
            <Icon name="lock" size={18} />
            <span>{t("mission_unlock_previous_steps")}</span>
          </div>
        {/if}

        {#if missionDetail.description}
          <div class="mission-detail-html">{@html sanitizeHtml(missionDetail.description)}</div>
        {/if}
        {#if missionDetail.notes}
          <div class="mission-detail-html mission-detail-notes">
            {@html sanitizeHtml(missionDetail.notes.replace(/\r?\n/g, "<br />"))}
          </div>
        {/if}

        {#if missionDetail.missions?.length}
          <MissionStepTree
            missions={missionDetail.missions}
            {challenging}
            {claiming}
            onOpenDetails={onOpenDetails}
            onChallenge={onChallenge}
            onClaim={onClaim}
          />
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
      {#if missionDetail && missionDetail.is_button_visible && missionDetail.link && !missionDetail.is_locked}
        <Button
          variant="primary"
          disabled={challenging}
          onclick={() => missionDetail && onChallenge(missionDetail)}
        >
          {t("mission_challenge")}
        </Button>
      {/if}
      {#if missionDetail?.is_claimable && !missionDetail.is_locked}
        <Button variant="primary" disabled={claiming} onclick={onClaimCurrent}>
          {claiming ? t("claiming") : t("claim")}
        </Button>
      {/if}
    </div>
  </div>
</div>

<style>
  .mission-detail-dialog {
    width: min(860px, calc(100vw - 32px));
    max-height: min(90vh, 960px);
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

  .mission-detail-lock-notice {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px;
    color: var(--dmm-text-main);
    background: var(--dmm-warn-bg);
    border-radius: var(--dmm-radius-card);
    font-size: 12px;
  }
</style>
