<script lang="ts">
  import { sanitizeHtml } from "#lib/html.js";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import MissionDetailPanel from "./MissionDetailPanel.svelte";
  import { locale, t } from "#lib/i18n.svelte";
  import type {
    MissionCatalogData,
    MissionDetail,
    MissionHeadline,
    MissionItem,
    MissionTermItem,
  } from "#lib/types.js";

  type MissionFilter = "all" | "limited" | "daily" | "weekly" | "monthly";
  type MedalPath = "/medal/" | "/medal/history/";
  type MissionSection = "limited" | "daily" | "weekly" | "monthly";

  interface Props {
    missionData: MissionCatalogData | null;
    missionHeadline: MissionHeadline | null;
    missionTerms: MissionTermItem[] | null;
    missionTermsError: string | null;
    detailPanel: MissionDetail | null;
    detailPanelOpen: boolean;
    detailPanelLoading: boolean;
    detailPanelError: string | null;
    isAdultMode: boolean;
    missionFilter: MissionFilter;
    profileRegistered: boolean;
    profileRegistrationUrl: string;
    setAdultMode: (adult: boolean) => void;
    openMissionDetail: (mission: { id: string; labels?: string[] }) => Promise<void>;
    openStepDetail: (mission: MissionDetail) => void;
    onChallenge: (mission: MissionDetail) => void;
    onClaim: (mission: MissionDetail) => void;
    onBackFromDetail: () => void;
    challenging: boolean;
    claiming: boolean;
    openMissionLink: (url: string) => void;
    openExternalUrl: (url: string | null) => Promise<void>;
    missionUrl: (path: MedalPath) => string;
    supportUrl: () => string;
    canClaimAll: boolean;
    claimingAll: boolean;
    onClaimAll: () => void;
    onClaimDetailRewards: () => void;
  }

  let {
    missionData,
    missionHeadline,
    missionTerms,
    missionTermsError,
    detailPanel,
    detailPanelOpen,
    detailPanelLoading,
    detailPanelError,
    isAdultMode,
    missionFilter = $bindable(),
    profileRegistered,
    profileRegistrationUrl,
    setAdultMode,
    openMissionDetail,
    openStepDetail,
    onChallenge,
    onClaim,
    onBackFromDetail,
    challenging,
    claiming,
    openMissionLink,
    openExternalUrl,
    missionUrl,
    supportUrl,
    canClaimAll,
    claimingAll,
    onClaimAll,
    onClaimDetailRewards,
  }: Props = $props();

  const sectionKeys: MissionSection[] = ["limited", "daily", "weekly", "monthly"];
  let missionSections = $derived(
    sectionKeys.map((key) => ({ key, items: missionData?.[key] ?? [] })),
  );
  let totalMissionCount = $derived(
    missionData
      ? missionData.limited.length +
          missionData.daily.length +
          missionData.weekly.length +
          missionData.monthly.length
      : 5,
  );
  let achievedLimited = $derived(
    missionData ? missionData.limited.filter((mission) => mission.achieved >= mission.requested).length : 0,
  );
  let achievedDaily = $derived(
    missionData ? missionData.daily.filter((mission) => mission.achieved >= mission.requested).length : 0,
  );
  let achievedWeekly = $derived(
    missionData ? missionData.weekly.filter((mission) => mission.achieved >= mission.requested).length : 0,
  );
  let achievedMonthly = $derived(
    missionData ? missionData.monthly.filter((mission) => mission.achieved >= mission.requested).length : 0,
  );

  function stripHtml(html: string | null): string {
    if (!html) return "";
    return html.replace(/<[^>]*>/g, " ").replace(/\s+/g, " ").trim();
  }

  function formatMissionPeriod(open: number | null, close: number | null): string {
    const formatDate = (value: number | null) =>
      value
        ? new Date(value * 1000).toLocaleDateString(locale(), {
            year: "numeric",
            month: "2-digit",
            day: "2-digit",
          })
        : "";
    if (!open) return formatDate(close);
    if (!close) return formatDate(open);
    return t("date_range", { start: formatDate(open), end: formatDate(close) });
  }

  function normalizedStatus(status: string): string {
    return status.trim().toLowerCase();
  }

  function missionStatusKey(status: string): string {
    switch (normalizedStatus(status)) {
      case "achieved":
        return "mission_reward_available";
      case "completed":
      case "complete":
        return "mission_completed";
      case "preparation":
      case "locked":
        return "mission_locked";
      case "challenge":
        return "mission_challenge_available";
      default:
        return "mission_in_progress";
    }
  }

  function missionStatusClass(status: string): string {
    switch (normalizedStatus(status)) {
      case "achieved":
        return "claimable";
      case "completed":
      case "complete":
        return "completed";
      case "preparation":
      case "locked":
        return "locked";
      default:
        return "";
    }
  }

  function missionRewardParts(mission: Pick<MissionItem, "m_medal" | "dmm_point" | "gr_point">) {
    return [
      mission.m_medal > 0
        ? t("mission_medal_amount", { amount: mission.m_medal.toLocaleString(locale()) })
        : null,
      mission.dmm_point > 0
        ? t("mission_dmm_point_amount", { amount: mission.dmm_point.toLocaleString(locale()) })
        : null,
      mission.gr_point > 0
        ? t("mission_gr_point_amount", { amount: mission.gr_point.toLocaleString(locale()) })
        : null,
    ].filter((part): part is string => part !== null);
  }

  function missionResetNote(section: MissionSection): string | null {
    switch (section) {
      case "daily":
        return t("mission_daily_reset_note");
      case "weekly":
        return t("mission_weekly_reset_note");
      case "monthly":
        return t("mission_monthly_reset_note");
      default:
        return null;
    }
  }

  function visibleMissionCount(): number {
    if (!missionData) return 0;
    return missionSections
      .filter(({ key }) => missionFilter === "all" || missionFilter === key)
      .reduce((count, section) => count + section.items.length, 0);
  }

  function headlineRewardLabel(): string | null {
    if (!missionHeadline?.reward) return null;
    const { reward_type, quantity } = missionHeadline.reward;
    const amount = quantity.toLocaleString(locale());
    switch (reward_type.toLowerCase()) {
      case "mmedal":
        return t("mission_medal_amount", { amount });
      case "dmmpoint":
        return t("mission_dmm_point_amount", { amount });
      case "grpoint":
        return t("mission_gr_point_amount", { amount });
      default:
        return quantity ? `${amount} ${reward_type}` : null;
    }
  }

  function handleTermsClick(event: MouseEvent) {
    const target = event.target;
    if (!(target instanceof Element)) return;
    const anchor = target.closest("a[href]");
    if (!anchor) return;
    const href = anchor.getAttribute("href");
    if (!href) return;
    event.preventDefault();
    void openExternalUrl(href);
  }
</script>

{#snippet missionCard(mission: MissionItem)}
  {@const rewards = missionRewardParts(mission)}
  {@const statusClass = missionStatusClass(mission.status)}
  <button
    type="button"
    class="mission-item-card"
    class:claimable={statusClass === "claimable"}
    class:completed={statusClass === "completed"}
    class:locked={statusClass === "locked"}
    onclick={() => void openMissionDetail(mission)}
  >
    <img
      src={mission.icon || "https://pics.dmm.com/digital/gameplayer/common/default.png"}
      alt=""
      class="mission-card-thumb"
      loading="lazy"
    />
    <span class="mission-card-content">
      <span class="mission-labels-row">
        {#if mission.labels.includes("new")}
          <span class="m-badge badge-new">{t("new")}</span>
        {/if}
        {#if mission.labels.includes("limited")}
          <span class="m-badge badge-limited">{t("limited")}</span>
        {/if}
        {#if mission.labels.includes("stepup")}
          <span class="m-badge badge-stepup">{t("step_up")}</span>
        {/if}
        {#if mission.labels.includes("lottery")}
          <span class="m-badge badge-lottery">{t("lottery")}</span>
        {/if}
      </span>
      <span class="mission-card-title">{mission.title}</span>
      <span class="mission-reward-line">
        {#each rewards as reward, index}
          {#if index > 0}<span aria-hidden="true"> / </span>{/if}
          {reward}
        {:else}
          {t("none")}
        {/each}
      </span>
      <span class="mission-footer-line">
        <span class={`mission-status-text ${statusClass}`}>{t(missionStatusKey(mission.status))}</span>
        <span>{mission.achieved}/{mission.requested} {t("clear")}</span>
        {#if mission.expire_at}
          <span class="mission-deadline-text">{t("mission_deadline", { date: mission.expire_at })}</span>
        {/if}
      </span>
    </span>
    {#if statusClass === "locked"}
      <span class="mission-lock-overlay" aria-hidden="true">
        <span class="mission-lock-icon"><Icon name="lock" size={22} /></span>
      </span>
    {/if}
  </button>
{/snippet}

      <div class="mission-view-layout">
        {#if detailPanelOpen}
          <MissionDetailPanel
            missionDetail={detailPanel}
            {missionTerms}
            {missionTermsError}
            loading={detailPanelLoading}
            error={detailPanelError}
            {challenging}
            {claiming}
            claimingAll={claimingAll}
            onBack={onBackFromDetail}
            onOpenDetails={openStepDetail}
            onChallenge={onChallenge}
            onClaim={onClaim}
            onClaimAll={onClaimDetailRewards}
            onOpenLink={openMissionLink}
          />
        {:else}
        <!-- Top Black Banner -->
        <div class="mission-top-black-banner">
          <div class="mission-banner-inner">
            <div class="mission-banner-left">
              <h1 class="mission-banner-title">{t("games_missions_2")}</h1>
            </div>
            <div class="mission-balance-badge">
              <span class="balance-label">{t("owned")}</span>
              <span class="balance-curr medal">
                <span class="curr-icon m-icon">M</span>
                <span class="curr-val">{missionData ? missionData.balance_m_medal : 0}</span>
              </span>
              <span class="balance-curr gr">
                <span class="curr-icon g-icon">G</span>
                <span class="curr-val">{missionData ? missionData.balance_gr_point : 0}</span>
              </span>
              <span class="balance-curr point">
                <span class="curr-icon p-icon">P</span>
                <span class="curr-val">{missionData ? missionData.balance_dmm_point : 0}</span>
              </span>
            </div>
          </div>
          <!-- Sub Navigation Tabs -->
          <div class="mission-subnav">
            <div class="subnav-tab active">{t("mission_list")}</div>
            <a
              href={missionUrl("/medal/")}
              target="_blank"
              rel="noreferrer"
              class="subnav-link"
              onclick={(e) => { e.preventDefault(); openExternalUrl(missionUrl("/medal/")); }}
            >
              {t("m_medal_exchange")} ↗
            </a>
            <a
              href={missionUrl("/medal/history/")}
              target="_blank"
              rel="noreferrer"
              class="subnav-link"
              onclick={(e) => { e.preventDefault(); openExternalUrl(missionUrl("/medal/history/")); }}
            >
              {t("m_medal_passbook")} ↗
            </a>
          </div>
        </div>

        <div class="mission-content-canvas">
          {#if !profileRegistered}
            <section class="mission-profile-gate" aria-labelledby="mission-profile-title">
              <span class="mission-profile-icon"><Icon name="person" size={24} /></span>
              <div class="mission-profile-copy">
                <h2 id="mission-profile-title">{t("profile_registration_required")}</h2>
                <p>{t("mission_profile_registration_notice")}</p>
              </div>
              <Button
                variant="primary"
                onclick={() => void openExternalUrl(profileRegistrationUrl)}
              >
                {t("register_profile")}
              </Button>
            </section>
          {:else}
          <!-- Headline mission (POST /v5/mission/headline) -->
          {#if missionHeadline}
            <div class="mission-headline-card">
              {#if missionHeadline.icon}
                <img src={missionHeadline.icon} alt="" class="mh-icon" />
              {/if}
              <div class="mh-body">
                <div class="mh-top-row">
                  <span class="mh-category">
                    {missionHeadline.category === "weekly"
                      ? t("weekly_missions")
                      : missionHeadline.category === "monthly"
                        ? t("monthly_missions")
                        : missionHeadline.category === "daily"
                          ? t("daily_missions")
                          : t("missions")}
                  </span>
                  {#each missionHeadline.labels as label}
                    <span class="mh-label">{label === "lottery" ? t("lottery") : label}</span>
                  {/each}
                  {#if missionHeadline.status}
                    <span class="mh-status"
                      >{missionHeadline.status === "progressing" ? t("running") : missionHeadline.status}</span
                    >
                  {/if}
                </div>
                <div class="mh-title">{missionHeadline.title}</div>
                {#if missionHeadline.objective}
                  <div class="mh-progress-row">
                    <span class="mh-progress-label">
                      {t("progress_2", { done: missionHeadline.objective.achieved, total: missionHeadline.objective.requested })}
                    </span>
                    <div class="mh-progress-track">
                      <div
                        class="mh-progress-fill"
                        style={`width:${Math.min(
                          100,
                          missionHeadline.objective.requested > 0
                            ? (missionHeadline.objective.achieved /
                                missionHeadline.objective.requested) *
                                100
                            : 0
                        )}%`}
                      ></div>
                    </div>
                  </div>
                {/if}
                {#if missionHeadline.reward}
                  <div class="mh-reward">
                    {headlineRewardLabel()}
                    {#if missionHeadline.reward.winners}{t("winners_lottery", { n: missionHeadline.reward.winners })}{/if}
                  </div>
                {/if}
                {#if missionHeadline.description}
                  <p class="mh-desc">{stripHtml(missionHeadline.description)}</p>
                {/if}
                <div class="mh-foot">
                  {#if formatMissionPeriod(missionHeadline.opened_at, missionHeadline.closed_at)}
                    <span class="mh-period">
                      {t("period", { period: formatMissionPeriod(missionHeadline.opened_at, missionHeadline.closed_at) })}
                    </span>
                  {/if}
                  <Button
                    variant="secondary"
                    size="sm"
                    onclick={() => missionHeadline && void openMissionDetail(missionHeadline)}
                  >
                    {t("view_notes")}
                  </Button>
                </div>
              </div>
            </div>
          {/if}

          {#if canClaimAll}
            <section class="mission-claim-banner" role="status">
              <span class="mission-claim-copy">
                <Icon name="gift" size={20} />
                <span>{t("mission_rewards_available")}</span>
              </span>
              <Button variant="primary" disabled={claimingAll} onclick={onClaimAll}>
                {claimingAll ? t("claiming") : t("claim_all_missions")}
              </Button>
            </section>
          {/if}

          <!-- Filter Pills Bar -->
          <div class="mission-filter-row">
            <div class="filter-pills-group">
              <button
                type="button"
                class="filter-pill"
                class:active={missionFilter === "all"}
                onclick={() => (missionFilter = "all")}
              >
                {t("all")} ({totalMissionCount})
              </button>
              <button
                type="button"
                class="filter-pill"
                class:active={missionFilter === "limited"}
                onclick={() => (missionFilter = "limited")}
              >
                {t("limited")} ({missionData ? missionData.limited.length : 0})
              </button>
              <button
                type="button"
                class="filter-pill"
                class:active={missionFilter === "daily"}
                onclick={() => (missionFilter = "daily")}
              >
                {t("daily")} ({missionData ? missionData.daily.length : 0})
              </button>
              <button
                type="button"
                class="filter-pill"
                class:active={missionFilter === "weekly"}
                onclick={() => (missionFilter = "weekly")}
              >
                {t("weekly")} ({missionData ? missionData.weekly.length : 0})
              </button>
              <button
                type="button"
                class="filter-pill"
                class:active={missionFilter === "monthly"}
                onclick={() => (missionFilter = "monthly")}
              >
                {t("monthly")} ({missionData ? missionData.monthly.length : 0})
              </button>
            </div>
            <button
              type="button"
              class="adult-mission-link"
              onclick={() => setAdultMode(!isAdultMode)}
            >
              {isAdultMode ? t("all_ages_missions") : t("r18_missions")}
            </button>
          </div>

          <!-- Main Two-Column Layout -->
          <div class="mission-columns-grid">
            <!-- Left Column: Mission Cards List -->
            <div class="mission-cards-col">
              {#if missionData}
                {#each missionSections as section (section.key)}
                  {#if (missionFilter === "all" || missionFilter === section.key) && section.items.length > 0}
                    <section class="mission-section-group" aria-labelledby={`mission-${section.key}-heading`}>
                      <div class="mission-section-heading">
                        <h3 id={`mission-${section.key}-heading`} class="mission-group-heading">
                          {section.key === "limited"
                            ? t("limited_missions")
                            : section.key === "daily"
                              ? t("daily_missions")
                              : section.key === "weekly"
                                ? t("weekly_missions")
                                : t("monthly_missions")}
                        </h3>
                        {#if missionResetNote(section.key)}
                          <p class="mission-reset-note">{missionResetNote(section.key)}</p>
                        {/if}
                      </div>
                      {#each section.items as mission (mission.id)}
                        {@render missionCard(mission)}
                      {/each}
                    </section>
                  {/if}
                {/each}
                {#if visibleMissionCount() === 0}
                  <p class="mission-empty-state">{t("no_active_missions")}</p>
                {/if}
              {:else}
                <p class="mission-empty-state" role="status">{t("loading_2")}</p>
              {/if}
            </div>

            <!-- Right Column: Achievement Status Box -->
            <div class="mission-sidebar-col">
              <div class="achievement-status-card">
                <div class="achievement-header">{t("progress")}</div>
                <div class="achievement-list">
                  <div class="achievement-row">
                    <span>{t("limited_missions")}</span>
                    <span class="achievement-count">{achievedLimited}/{missionData ? missionData.limited.length : 0}</span>
                  </div>
                  <div class="achievement-row">
                    <span>{t("today_s_daily_missions")}</span>
                    <span class="achievement-count">{achievedDaily}/{missionData ? missionData.daily.length : 0}</span>
                  </div>
                  <div class="achievement-row">
                    <span>{t("this_week_s_weekly_missions")}</span>
                    <span class="achievement-count">{achievedWeekly}/{missionData ? missionData.weekly.length : 0}</span>
                  </div>
                  <div class="achievement-row">
                    <span>{t("this_month_s_monthly_missions")}</span>
                    <span class="achievement-count">{achievedMonthly}/{missionData ? missionData.monthly.length : 0}</span>
                  </div>
                </div>
                <div class="achievement-links">
                  <a
                    href="https://www.pointclub.dmm.com/get/offerwall"
                    target="_blank"
                    rel="noreferrer"
                    class="help-link-row"
                    onclick={(e) => { e.preventDefault(); openExternalUrl('https://www.pointclub.dmm.com/get/offerwall'); }}
                  >
                    {t("browser_missions")}
                  </a>
                  <a
                    href="https://support.dmm.com/"
                    target="_blank"
                    rel="noreferrer"
                    class="help-link-row"
                    onclick={(e) => { e.preventDefault(); openExternalUrl(supportUrl()); }}
                  >
                    {t("mission_help")}
                  </a>
                </div>
              </div>
            </div>
          </div>
          {#if missionTermsError}
            <p class="mission-terms-error" role="alert">
              {t("couldn_t_load_mission_terms", { error: missionTermsError })}
            </p>
          {:else if missionTerms?.length}
            <section class="mission-terms" aria-labelledby="mission-terms-heading">
              <h2 id="mission-terms-heading">{t("mission_terms")}</h2>
              {#each missionTerms as term, index}
                <article class="mission-term">
                  {#if term.title}
                    <h3>{term.title}</h3>
                  {:else}
                    <h3 class="visually-hidden">{t("mission_note_number", { number: index + 1 })}</h3>
                  {/if}
                  {#if term.body}
                    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
                    <div class="mission-term-body" onclick={handleTermsClick}>
                      {@html sanitizeHtml(term.body)}
                    </div>
                  {/if}
                </article>
              {/each}
            </section>
          {/if}
          {/if}
        </div>
        {/if}
      </div>

<style>
 .mission-item-card {
    position: relative;
    width: 100%;
    min-width: 0;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .mission-item-card:hover {
    border-color: var(--dmm-orange);
  }

  .mission-item-card:focus-visible {
    outline: 2px solid var(--dmm-info-border);
    outline-offset: 2px;
  }

  .mission-item-card.claimable {
    border-color: var(--dmm-orange);
  }

  /* ========================================================
     MISSION (ミッション一覧) 1:1 STYLES
     ======================================================== */
  .mission-view-layout {
    width: 100%;
    height: 100%;
    overflow-y: auto;
    box-sizing: border-box;
    padding-bottom: var(--download-dock-h, 0px);
    background: var(--dmm-surface-sunken);
    display: flex;
    flex-direction: column;
  }

  .mission-top-black-banner {
    background: var(--dmm-chrome-bg);
    color: var(--dmm-chrome-text);
    padding: 24px 32px 0 32px;
  }

  .mission-banner-inner {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 16px;
  }

  .mission-banner-title {
    font-size: 24px;
    font-weight: bold;
    margin: 0;
    color: var(--dmm-chrome-text);
    letter-spacing: 0.5px;
  }

  .mission-balance-badge {
    display: flex;
    align-items: center;
    gap: 14px;
    background: var(--dmm-chrome-track);
    padding: 6px 16px;
    border-radius: 20px;
    font-size: 12px;
  }

  .balance-label {
    color: var(--dmm-chrome-text-muted);
    font-size: 11px;
  }

  .balance-curr {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .curr-icon {
    display: inline-flex;
    justify-content: center;
    align-items: center;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    font-size: 10px;
    font-weight: bold;
  }

  .m-icon {
    background: var(--dmm-currency-m);
    color: var(--dmm-chrome-text);
  }

  .g-icon {
    background: var(--dmm-currency-g);
    color: var(--dmm-chrome-text);
  }

  .p-icon {
    background: var(--dmm-currency-p);
    color: var(--dmm-chrome-text);
    border-radius: 3px;
  }

  .curr-val {
    font-weight: bold;
    font-size: 13px;
    color: var(--dmm-chrome-text);
  }

  .mission-subnav {
    display: flex;
    gap: 24px;
    font-size: 14px;
    border-bottom: 1px solid var(--dmm-chrome-border);
  }

  .subnav-tab {
    padding: 8px 4px 12px 4px;
    color: var(--dmm-chrome-text);
    font-weight: bold;
    border-bottom: 3px solid var(--dmm-chrome-text);
    cursor: pointer;
  }

  .subnav-link {
    padding: 8px 4px 12px 4px;
    color: var(--dmm-chrome-text-muted);
    text-decoration: none;
    cursor: pointer;
  }

  .subnav-link:hover {
    color: var(--dmm-chrome-text);
  }

  .mission-content-canvas {
    max-width: 1080px;
    width: 100%;
    margin: 0 auto;
    padding: 24px 20px 48px 20px;
    box-sizing: border-box;
  }

  .mission-filter-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 20px;
  }

  .filter-pills-group {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }

  .filter-pill {
    display: inline-flex;
    align-items: center;
    min-height: var(--dmm-control-h-sm);
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: 16px;
    padding: 6px 14px;
    font-size: 12px;
    color: var(--dmm-text-muted);
    cursor: pointer;
    transition: all 0.15s;
  }

  .filter-pill:hover {
    background: var(--dmm-surface-muted);
  }

  .filter-pill.active {
    background: var(--dmm-info-bg);
    border-color: var(--dmm-info-border);
    color: var(--dmm-info-text);
    font-weight: bold;
  }

  .adult-mission-link {
    background: none;
    border: none;
    color: var(--dmm-danger);
    font-size: 12px;
    font-weight: bold;
    cursor: pointer;
    padding: 0;
  }

  .adult-mission-link:hover {
    text-decoration: underline;
  }

  .mission-columns-grid {
    display: grid;
    grid-template-columns: 1fr 280px;
    gap: 24px;
    align-items: start;
  }

  .mission-cards-col {
    display: flex;
    flex-direction: column;
    gap: 24px;
  }

  .mission-section-group {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .mission-group-heading {
    font-size: 16px;
    font-weight: bold;
    color: var(--dmm-text-main);
    margin: 0;
  }

  .mission-item-card {
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-card);
    padding: 16px;
    display: flex;
    gap: 16px;
    align-items: center;
    box-shadow: var(--dmm-shadow-card);
  }

  .mission-card-thumb {
    width: 72px;
    height: 72px;
    border-radius: 8px;
    object-fit: cover;
    flex-shrink: 0;
    background: var(--dmm-surface-sunken);
  }

  .mission-card-content {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .mission-labels-row {
    display: flex;
    gap: 6px;
    margin-bottom: 2px;
  }

  .m-badge {
    font-size: 10px;
    font-weight: bold;
    padding: 2px 6px;
    border-radius: 4px;
  }

  .badge-new {
    background: var(--dmm-red);
    color: var(--dmm-text-inverse);
  }

  .badge-limited {
    background: var(--dmm-warn-bg);
    color: var(--dmm-warn-text);
    border: 1px solid var(--dmm-warn-border);
  }

  .badge-stepup {
    background: var(--dmm-stepup-bg);
    color: var(--dmm-stepup-text);
    border: 1px solid var(--dmm-stepup-border);
  }

  .badge-lottery {
    background: var(--dmm-info-bg);
    color: var(--dmm-info-text);
    border: 1px solid var(--dmm-info-border);
  }

  .mission-card-title {
    font-size: 14px;
    font-weight: bold;
    color: var(--dmm-text-main);
    line-height: 1.4;
  }

  .mission-reward-line {
    font-size: 13px;
    font-weight: bold;
    color: var(--dmm-orange-ink);
    margin-top: 2px;
  }

  .reward-icon {
    font-size: 12px;
  }

  .mission-footer-line {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: var(--dmm-text-muted);
    margin-top: 4px;
  }

  .achievement-status-card {
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-card);
    padding: 18px;
    box-shadow: var(--dmm-shadow-card);
  }

  .achievement-header {
    font-size: 15px;
    font-weight: bold;
    color: var(--dmm-text-main);
    margin-bottom: 14px;
  }

  .achievement-list {
    display: flex;
    flex-direction: column;
  }

  .achievement-row {
    display: flex;
    justify-content: space-between;
    font-size: 12px;
    color: var(--dmm-text-muted);
    padding: 8px 0;
    border-bottom: 1px dashed var(--dmm-gray-border);
  }

  .achievement-count {
    font-weight: bold;
    color: var(--dmm-text-main);
  }

  .achievement-links {
    margin-top: 16px;
    padding-top: 12px;
    border-top: 1px solid var(--dmm-gray-border);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .help-link-row {
    font-size: 12px;
    color: var(--dmm-blue-text);
    text-decoration: none;
    cursor: pointer;
  }

  .help-link-row:hover {
    text-decoration: underline;
  }
  /* Headline mission card (POST /v5/mission/headline) */
  .mission-headline-card {
    display: flex;
    gap: 14px;
    padding: 14px 16px;
    margin-bottom: 16px;
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-left: 3px solid var(--dmm-orange);
    border-radius: 6px;
  }
  .mh-icon {
    flex: 0 0 auto;
    width: 56px;
    height: 56px;
    object-fit: contain;
    border-radius: 4px;
  }
  .mh-body {
    flex: 1;
    min-width: 0;
  }
  .mh-top-row {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .mh-category {
    font-size: 11px;
    font-weight: 700;
    color: var(--dmm-orange-ink);
  }
  .mh-label {
    font-size: 10px;
    padding: 1px 6px;
    border-radius: 3px;
    background: var(--dmm-warn-bg);
    color: var(--dmm-warn-text);
  }
  .mh-status {
    font-size: 10px;
    padding: 1px 6px;
    border-radius: 3px;
    background: var(--dmm-success-bg);
    color: var(--dmm-success-text);
  }
  .mh-title {
    margin-top: 4px;
    font-size: 14px;
    font-weight: 700;
    color: var(--dmm-text-main);
  }
  .mh-progress-row {
    margin-top: 8px;
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .mh-progress-label {
    flex: 0 0 auto;
    font-size: 11px;
    color: var(--dmm-text-muted);
  }
  .mh-progress-track {
    flex: 1;
    height: 5px;
    border-radius: 3px;
    background: var(--dmm-surface-sunken);
    overflow: hidden;
  }
  .mh-progress-fill {
    height: 100%;
    background: var(--dmm-orange);
    border-radius: 3px;
  }
  .mh-reward {
    margin-top: 6px;
    font-size: 12px;
    color: var(--dmm-text-main);
  }
  .mh-desc {
    margin: 6px 0 0;
    font-size: 11px;
    line-height: 1.6;
    color: var(--dmm-text-muted);
    display: -webkit-box;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .mh-foot {
    margin-top: 8px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .mh-period {
    font-size: 11px;
    color: var(--dmm-text-muted);
  }

  .mission-profile-gate,
  .mission-claim-banner {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 18px 20px;
    margin-bottom: 20px;
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-card);
    box-shadow: var(--dmm-shadow-card);
  }

  .mission-profile-gate {
    border-left: 4px solid var(--dmm-orange);
  }

  .mission-profile-icon {
    display: grid;
    flex: none;
    width: 44px;
    height: 44px;
    place-items: center;
    color: var(--dmm-orange-ink);
    background: var(--dmm-warn-bg);
    border-radius: 50%;
  }

  .mission-profile-copy {
    flex: 1;
    min-width: 0;
  }

  .mission-profile-copy h2,
  .mission-terms h2 {
    margin: 0;
    color: var(--dmm-text-main);
    font-size: 15px;
    font-weight: 700;
  }

  .mission-profile-copy p {
    margin: 5px 0 0;
    color: var(--dmm-text-muted);
    font-size: 12px;
    line-height: 1.5;
  }

  .mission-claim-banner {
    justify-content: space-between;
    border-left: 4px solid var(--dmm-success-border);
  }

  .mission-claim-copy {
    display: flex;
    align-items: center;
    gap: 10px;
    color: var(--dmm-success-text);
    font-size: 13px;
    font-weight: 700;
  }

  .mission-section-heading {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 6px 12px;
  }

  .mission-reset-note {
    margin: 0;
    color: var(--dmm-text-muted);
    font-size: 11px;
  }

  .mission-item-card {
    appearance: none;
    border: 1px solid var(--dmm-gray-border);
    transition: border-color 0.15s, box-shadow 0.15s;
  }

  .mission-item-card.claimable {
    box-shadow: 0 0 0 1px var(--dmm-orange);
  }

  .mission-item-card.completed {
    border-color: var(--dmm-success-border);
  }

  .mission-item-card.locked {
    cursor: pointer;
  }

  .mission-card-content {
    min-width: 0;
  }

  .mission-labels-row:empty {
    display: none;
  }

  .mission-footer-line {
    align-items: center;
    flex-wrap: wrap;
    gap: 4px 12px;
  }

  .mission-status-text {
    font-weight: 700;
  }

  .mission-status-text.claimable {
    color: var(--dmm-orange-ink);
  }

  .mission-status-text.completed {
    color: var(--dmm-success-text);
  }

  .mission-status-text.locked {
    color: var(--dmm-text-muted);
  }

  .mission-lock-overlay {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: color-mix(in srgb, var(--dmm-surface) 64%, transparent);
    border-radius: inherit;
    pointer-events: none;
  }

  .mission-lock-icon {
    display: grid;
    width: 52px;
    height: 52px;
    place-items: center;
    color: var(--dmm-text-main);
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: 50%;
    box-shadow: var(--dmm-shadow-card);
  }

  .mission-empty-state {
    padding: 24px;
    color: var(--dmm-text-muted);
    text-align: center;
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-card);
  }

  .mission-terms {
    display: flex;
    flex-direction: column;
    gap: 12px;
    margin-top: 24px;
    padding: 20px;
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-card);
  }

  .mission-term {
    padding-top: 12px;
    border-top: 1px solid var(--dmm-gray-border);
  }

  .mission-term h3 {
    margin: 0 0 6px;
    color: var(--dmm-text-main);
    font-size: 12px;
  }

  .mission-term-body {
    color: var(--dmm-text-muted);
    font-size: 11px;
    line-height: 1.65;
    overflow-wrap: anywhere;
  }

  .mission-term-body :global(a) {
    color: var(--dmm-blue-text);
    text-decoration: underline;
  }

  .mission-term-body :global(p) {
    margin: 5px 0;
  }

  .mission-terms-error {
    color: var(--dmm-danger);
    font-size: 12px;
  }

  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    padding: 0;
    margin: -1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
    border: 0;
  }

  @media (max-width: 760px) {
    .mission-top-black-banner {
      padding: 18px 16px 0;
    }

    .mission-banner-inner {
      align-items: flex-start;
      gap: 12px;
    }

    .mission-banner-title {
      font-size: 20px;
    }

    .mission-balance-badge {
      gap: 8px;
      padding: 6px 10px;
    }

    .mission-subnav {
      gap: 14px;
      overflow-x: auto;
    }

    .mission-content-canvas {
      padding: 18px 14px 32px;
    }

    .mission-columns-grid {
      grid-template-columns: minmax(0, 1fr);
    }

    .mission-profile-gate {
      flex-wrap: wrap;
    }

    .mission-profile-gate :global(button) {
      width: 100%;
    }

    .mission-item-card {
      padding: 12px;
      gap: 12px;
    }

    .mission-card-thumb {
      width: 56px;
      height: 56px;
    }
  }
</style>
