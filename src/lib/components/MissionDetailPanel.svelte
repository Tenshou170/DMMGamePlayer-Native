<script lang="ts">
  import { sanitizeHtml } from "#lib/html.js";
  import { locale, t } from "#lib/i18n.svelte";
  import type { MissionDetail, MissionTermItem } from "#lib/types.js";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import MissionRelatedApps from "./MissionRelatedApps.svelte";
  import MissionStepTree from "./MissionStepTree.svelte";

  let {
    missionDetail,
    missionTerms,
    missionTermsError,
    loading,
    error,
    challenging,
    claiming,
    claimingAll,
    onBack,
    onOpenDetails,
    onChallenge,
    onClaim,
    onClaimAll,
    onOpenLink,
  }: {
    missionDetail: MissionDetail | null;
    missionTerms: MissionTermItem[] | null;
    missionTermsError: string | null;
    loading: boolean;
    error: string | null;
    challenging: boolean;
    claiming: boolean;
    claimingAll: boolean;
    onBack: () => void;
    onOpenDetails: (mission: MissionDetail) => void;
    onChallenge: (mission: MissionDetail) => void;
    onClaim: (mission: MissionDetail) => void;
    onClaimAll: () => void;
    onOpenLink: (url: string) => void;
  } = $props();

  function rewardParts(mission: MissionDetail): string[] {
    return [
      mission.m_medal
        ? t("mission_medal_amount", { amount: mission.m_medal.toLocaleString(locale()) })
        : null,
      mission.dmm_point
        ? t("mission_dmm_point_amount", { amount: mission.dmm_point.toLocaleString(locale()) })
        : null,
      mission.gr_point
        ? t("mission_gr_point_amount", { amount: mission.gr_point.toLocaleString(locale()) })
        : null,
    ].filter((reward): reward is string => reward !== null);
  }

  function progressPercent(mission: MissionDetail): number {
    if (mission.requested <= 0) return 0;
    return Math.min(100, (mission.achieved / mission.requested) * 100);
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

  function handleRichTextClick(event: MouseEvent) {
    const target = event.target;
    if (!(target instanceof Element)) return;
    const anchor = target.closest("a[href]");
    if (!anchor) return;
    const href = anchor.getAttribute("href");
    if (!href) return;
    event.preventDefault();
    onOpenLink(href);
  }
</script>

<section class="mission-detail-page" aria-labelledby="mission-detail-page-title">
  <div class="mission-detail-page-inner">
    <button type="button" class="mission-detail-back" onclick={onBack}>
      <Icon name="chevron-left" />
      {t("mission_detail_back_to_list")}
    </button>

    {#if loading}
      <p class="mission-detail-loading" role="status">{t("loading_2")}</p>
    {:else if missionDetail}
      <article class="mission-detail-summary">
        <div class="mission-detail-summary-head">
          {#if missionDetail.icon}
            <img class="mission-detail-logo" src={missionDetail.icon} alt="" />
          {/if}
          <div class="mission-detail-summary-copy">
            <div class="mission-detail-summary-meta">
              <span class="mission-detail-category">{missionDetail.category}</span>
              <span class="mission-detail-status">
                {missionDetail.is_locked ? t("mission_locked") : statusLabel(missionDetail.status)}
              </span>
            </div>
            <h1 id="mission-detail-page-title">{missionDetail.title}</h1>
            {#if missionDetail.expire_at}
              <p>{t("mission_deadline", { date: missionDetail.expire_at })}</p>
            {/if}
          </div>
        </div>

        <MissionRelatedApps
          apps={missionDetail.related_apps.length === 1 ? [] : missionDetail.related_apps}
          onOpenLink={onOpenLink}
        />

        {#if missionDetail.requested > 0}
          <div class="mission-detail-progress">
            <div class="mission-detail-progress-label">
              <span>{t("mission_progress", { done: missionDetail.achieved, total: missionDetail.requested })}</span>
              <span>{Math.round(progressPercent(missionDetail))}%</span>
            </div>
            <div class="mission-detail-progress-track">
              <span style={`width: ${progressPercent(missionDetail)}%`}></span>
            </div>
          </div>
        {/if}

        {#if rewardParts(missionDetail).length}
          <div class="mission-detail-rewards">
            <strong>{t("reward")}</strong>
            <span>{rewardParts(missionDetail).join(" / ")}</span>
          </div>
        {/if}

        {#if missionDetail.description}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <div class="mission-detail-richtext" onclick={handleRichTextClick}>
            {@html sanitizeHtml(missionDetail.description)}
          </div>
        {/if}
        {#if missionDetail.is_locked}
          <div class="mission-detail-lock-notice" role="note">
            <Icon name="lock" size={18} />
            <span>{t("mission_unlock_previous_steps")}</span>
          </div>
        {/if}

        {#if missionDetail.is_button_visible && missionDetail.link && !missionDetail.is_locked}
          <div class="mission-detail-summary-actions">
            <Button
              variant="secondary"
              disabled={challenging}
              onclick={() => missionDetail && onChallenge(missionDetail)}
            >
              {challenging ? t("loading_2") : t("mission_challenge")}
            </Button>
          </div>
        {/if}
      </article>

      {#if missionDetail.show_reward_bulk_claim_banner}
        <section class="mission-detail-bulk-claim" role="status">
          <span>
            <Icon name="gift" size={20} />
            {t("mission_rewards_available")}
          </span>
          <Button variant="primary" disabled={claimingAll} onclick={onClaimAll}>
            {claimingAll ? t("claiming") : t("claim_all_missions")}
          </Button>
        </section>
      {/if}

      {#if missionDetail.missions.length}
        <div class="mission-detail-groups">
          {#each missionDetail.missions as step (step.id)}
            <section class="mission-detail-group">
              <div class="mission-detail-group-heading">
                <h2>{step.title}</h2>
                <span class="mission-detail-group-status">{statusLabel(step.status)}</span>
                {#if step.requested > 0}
                  <span>{t("mission_progress", { done: step.achieved, total: step.requested })}</span>
                {/if}
                {#if rewardParts(step).length}
                  <span class="mission-detail-group-reward">{rewardParts(step).join(" / ")}</span>
                {/if}
              </div>
              {#if step.notes}
                <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
                <div class="mission-detail-richtext" onclick={handleRichTextClick}>
                  {@html sanitizeHtml(step.notes)}
                </div>
              {/if}
              <MissionStepTree
                missions={step.missions.length ? step.missions : [step]}
                lockFollowing={step.is_locked}
                {challenging}
                {claiming}
                onOpenDetails={onOpenDetails}
                onChallenge={onChallenge}
                onClaim={onClaim}
              />
            </section>
          {/each}
        </div>
      {/if}

      {#if error}
        <p class="mission-detail-error" role="alert">{error}</p>
      {/if}

      {#if missionTermsError}
        <p class="mission-detail-error" role="alert">
          {t("couldn_t_load_mission_terms", { error: missionTermsError })}
        </p>
      {/if}
      {#if missionDetail.notes || missionTerms?.length}
        <section class="mission-detail-terms">
          <h2>{t("mission_terms")}</h2>
          {#if missionDetail.notes}
            <article>
              <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
              <div class="mission-detail-richtext" onclick={handleRichTextClick}>
                {@html sanitizeHtml(missionDetail.notes.replace(/\r?\n/g, "<br />"))}
              </div>
            </article>
          {/if}
          {#each missionTerms ?? [] as term, index}
            <article>
              {#if term.title}<h3>{term.title}</h3>{/if}
              {#if term.body}
                <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
                <div class="mission-detail-richtext" onclick={handleRichTextClick}>
                  {@html sanitizeHtml(term.body.replace(/\r?\n/g, "<br />"))}
                </div>
              {:else if !term.title}
                <p>{t("mission_note_number", { number: index + 1 })}</p>
              {/if}
            </article>
          {/each}
        </section>
      {/if}
    {:else if error}
      <p class="mission-detail-error" role="alert">{error}</p>
    {/if}
  </div>
</section>

<style>
  .mission-detail-page {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    background: var(--dmm-surface-sunken);
  }

  .mission-detail-page-inner {
    width: min(100%, 1040px);
    margin: 0 auto;
    padding: 28px 24px 64px;
  }

  .mission-detail-back {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 36px;
    margin-bottom: 20px;
    padding: 0;
    color: var(--dmm-blue-text);
    font: inherit;
    font-size: 13px;
    background: none;
    border: 0;
    cursor: pointer;
  }

  .mission-detail-back:hover {
    text-decoration: underline;
  }

  .mission-detail-summary {
    display: flex;
    flex-direction: column;
    gap: 18px;
    padding: 28px;
    background: var(--dmm-surface);
    border-radius: 18px;
    box-shadow: var(--dmm-shadow-card);
  }

  .mission-detail-summary-head {
    display: flex;
    align-items: flex-start;
    gap: 20px;
  }

  .mission-detail-logo {
    width: 96px;
    height: 96px;
    flex: none;
    object-fit: cover;
    border-radius: 8px;
  }

  .mission-detail-summary-copy {
    min-width: 0;
  }

  .mission-detail-summary-copy h1 {
    margin: 6px 0;
    color: var(--dmm-text-main);
    font-size: 22px;
    line-height: 1.4;
  }

  .mission-detail-summary-copy p {
    margin: 4px 0 0;
    color: var(--dmm-text-muted);
    font-size: 12px;
  }

  .mission-detail-summary-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .mission-detail-category,
  .mission-detail-status {
    padding: 3px 8px;
    color: var(--dmm-text-muted);
    font-size: 10px;
    background: var(--dmm-surface-muted);
    border-radius: 999px;
  }

  .mission-detail-status {
    color: var(--dmm-orange-ink);
    background: var(--dmm-warn-bg);
  }

  .mission-detail-progress-label {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 8px;
    color: var(--dmm-text-muted);
    font-size: 12px;
  }

  .mission-detail-progress-track {
    height: 6px;
    overflow: hidden;
    background: var(--dmm-surface-sunken);
    border-radius: 999px;
  }

  .mission-detail-progress-track > span {
    display: block;
    height: 100%;
    background: var(--dmm-orange);
    border-radius: inherit;
  }

  .mission-detail-rewards {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 12px;
    color: var(--dmm-text-main);
    font-size: 13px;
  }

  .mission-detail-richtext {
    color: var(--dmm-text-muted);
    font-size: 13px;
    line-height: 1.7;
    overflow-wrap: anywhere;
  }

  .mission-detail-richtext :global(p) {
    margin: 6px 0;
  }

  .mission-detail-richtext :global(a) {
    color: var(--dmm-blue-text);
    text-decoration: underline;
  }

  .mission-detail-group-reward {
    color: var(--dmm-orange-ink);
    font-weight: 700;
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

  .mission-detail-summary-actions {
    display: flex;
    justify-content: flex-end;
  }

  .mission-detail-groups {
    display: flex;
    flex-direction: column;
    gap: 28px;
    margin-top: 40px;
  }

  .mission-detail-bulk-claim {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-top: 20px;
    padding: 16px 20px;
    color: var(--dmm-text-main);
    background: var(--dmm-success-bg);
    border-left: 4px solid var(--dmm-success-border);
    border-radius: var(--dmm-radius-card);
  }

  .mission-detail-bulk-claim > span {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 13px;
    font-weight: 600;
  }

  .mission-detail-group {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .mission-detail-group-heading {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
  }

  .mission-detail-group-status {
    flex: none;
    padding: 3px 8px;
    color: var(--dmm-text-muted);
    font-size: 10px;
    background: var(--dmm-surface-muted);
    border-radius: 999px;
  }

  .mission-detail-group-heading h2 {
    margin: 0;
    color: var(--dmm-text-main);
    font-size: 22px;
    line-height: 1.5;
    overflow-wrap: anywhere;
  }

  .mission-detail-group-heading > span {
    flex: none;
    color: var(--dmm-text-muted);
    font-size: 11px;
  }

  .mission-detail-terms {
    display: flex;
    flex-direction: column;
    gap: 14px;
    margin-top: 48px;
    padding: 0 4px;
  }

  .mission-detail-terms h2 {
    margin: 0;
    color: var(--dmm-text-muted);
    font-size: 16px;
    font-weight: 500;
  }

  .mission-detail-terms article {
    padding-left: 18px;
  }

  .mission-detail-terms h3 {
    margin: 0 0 6px;
    color: var(--dmm-text-main);
    font-size: 12px;
  }

  .mission-detail-loading,
  .mission-detail-error {
    padding: 20px;
    color: var(--dmm-text-muted);
    text-align: center;
  }

  .mission-detail-error {
    color: var(--dmm-danger);
  }

  @media (max-width: 680px) {
    .mission-detail-page-inner {
      padding: 18px 14px 40px;
    }

    .mission-detail-summary {
      padding: 18px;
    }

    .mission-detail-summary-head {
      gap: 12px;
    }

    .mission-detail-logo {
      width: 68px;
      height: 68px;
    }

    .mission-detail-summary-copy h1 {
      font-size: 17px;
    }

    .mission-detail-group-heading {
      align-items: flex-start;
      flex-direction: column;
      gap: 4px;
    }

    .mission-detail-group-heading h2 {
      font-size: 18px;
    }
  }
</style>
