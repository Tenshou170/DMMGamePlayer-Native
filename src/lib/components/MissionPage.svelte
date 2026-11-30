<script lang="ts">
  import Button from "./Button.svelte";
  import { locale, t } from "#lib/i18n.svelte";
  import type { MissionCatalogData, MissionHeadline, MissionItem } from "#lib/types.js";

  type MissionFilter = "all" | "limited" | "daily" | "weekly" | "monthly";
  type MedalPath = "/medal/" | "/medal/history/";

  interface Props {
    missionData: MissionCatalogData | null;
    missionHeadline: MissionHeadline | null;
    isAdultMode: boolean;
    missionFilter: MissionFilter;
    setAdultMode: (adult: boolean) => void;
    openMissionDetail: (mission: { id: string }) => Promise<void>;
    openExternalUrl: (url: string | null) => Promise<void>;
    missionUrl: (path: MedalPath) => string;
    supportUrl: () => string;
  }

  let {
    missionData,
    missionHeadline,
    isAdultMode,
    missionFilter = $bindable(),
    setAdultMode,
    openMissionDetail,
    openExternalUrl,
    missionUrl,
    supportUrl,
  }: Props = $props();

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
</script>

      <div class="mission-view-layout">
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
                    {t("reward_m_medals", { count: missionHeadline.reward.quantity.toLocaleString(locale()) })}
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
              {#if missionFilter === "all" || missionFilter === "limited"}
                <div class="mission-section-group">
                  <h3 class="mission-group-heading">{t("limited_missions")}</h3>
                  {#each (missionData ? missionData.limited : []) as m}
                    <div
                    class="mission-item-card"
                    class:claimable={m.status === "achieved"}
                    role="button"
                    tabindex="0"
                    onclick={() => void openMissionDetail(m)}
                    onkeydown={(e) => {
                      if (e.key === "Enter" || e.key === " ") {
                        e.preventDefault();
                        void openMissionDetail(m);
                      }
                    }}
                  >
                      <img src={m.icon || "https://pics.dmm.com/digital/gameplayer/common/default.png"} alt={m.title} class="mission-card-thumb" />
                      <div class="mission-card-content">
                        <div class="mission-labels-row">
                          {#if m.labels.includes("new")}
                            <span class="m-badge badge-new">{t("new")}</span>
                          {/if}
                          {#if m.labels.includes("limited")}
                            <span class="m-badge badge-limited">{t("limited")}</span>
                          {/if}
                          {#if m.labels.includes("stepup")}
                            <span class="m-badge badge-stepup">{t("step_up")}</span>
                          {/if}
                          {#if m.labels.includes("lottery")}
                            <span class="m-badge badge-lottery">{t("lottery")}</span>
                          {/if}
                        </div>
                        <div class="mission-card-title">{m.title}</div>
                        <div class="mission-reward-line">
                          <span class="reward-icon">Ⓜ</span> +{m.m_medal}
                        </div>
                        <div class="mission-footer-line">
                          <span class="mission-status-text">{m.achieved}/{m.requested} {t("clear")}</span>
                          {#if m.expire_at}
                            <span class="mission-deadline-text">{t("mission_deadline", { date: m.expire_at })}</span>
                          {/if}
                        </div>
                      </div>
                    </div>
                  {/each}
                </div>
              {/if}

              {#if (missionFilter === "all" || missionFilter === "daily") && missionData && missionData.daily.length > 0}
                <div class="mission-section-group">
                  <h3 class="mission-group-heading">{t("daily_missions")}</h3>
                  {#each missionData.daily as m}
                    <div
                    class="mission-item-card"
                    class:claimable={m.status === "achieved"}
                    role="button"
                    tabindex="0"
                    onclick={() => void openMissionDetail(m)}
                    onkeydown={(e) => {
                      if (e.key === "Enter" || e.key === " ") {
                        e.preventDefault();
                        void openMissionDetail(m);
                      }
                    }}
                  >
                      <img src={m.icon || "https://pics.dmm.com/digital/gameplayer/common/default.png"} alt={m.title} class="mission-card-thumb" />
                      <div class="mission-card-content">
                        <div class="mission-card-title">{m.title}</div>
                        <div class="mission-reward-line">
                          <span class="reward-icon">Ⓜ</span> +{m.m_medal}
                        </div>
                        <div class="mission-footer-line">
                          <span class="mission-status-text">{m.achieved}/{m.requested} {t("clear")}</span>
                          {#if m.expire_at}
                            <span class="mission-deadline-text">{t("mission_deadline", { date: m.expire_at })}</span>
                          {/if}
                        </div>
                      </div>
                    </div>
                  {/each}
                </div>
              {/if}

              {#if (missionFilter === "all" || missionFilter === "weekly") && missionData && missionData.weekly.length > 0}
                <div class="mission-section-group">
                  <h3 class="mission-group-heading">{t("weekly_missions")}</h3>
                  {#each missionData.weekly as m}
                    <div
                    class="mission-item-card"
                    class:claimable={m.status === "achieved"}
                    role="button"
                    tabindex="0"
                    onclick={() => void openMissionDetail(m)}
                    onkeydown={(e) => {
                      if (e.key === "Enter" || e.key === " ") {
                        e.preventDefault();
                        void openMissionDetail(m);
                      }
                    }}
                  >
                      <img src={m.icon || "https://pics.dmm.com/digital/gameplayer/common/default.png"} alt={m.title} class="mission-card-thumb" />
                      <div class="mission-card-content">
                        <div class="mission-labels-row">
                          {#if m.labels.includes("lottery")}
                            <span class="m-badge badge-lottery">{t("lottery")}</span>
                          {/if}
                        </div>
                        <div class="mission-card-title">{m.title}</div>
                        <div class="mission-reward-line">
                          <span class="reward-icon">Ⓜ</span> +{m.m_medal}
                        </div>
                        <div class="mission-footer-line">
                          <span class="mission-status-text">{m.achieved}/{m.requested} {t("clear")}</span>
                          {#if m.expire_at}
                            <span class="mission-deadline-text">{t("mission_deadline", { date: m.expire_at })}</span>
                          {/if}
                        </div>
                      </div>
                    </div>
                  {/each}
                </div>
              {/if}

              {#if (missionFilter === "all" || missionFilter === "monthly") && missionData && missionData.monthly.length > 0}
                <div class="mission-section-group">
                  <h3 class="mission-group-heading">{t("monthly_missions")}</h3>
                  {#each missionData.monthly as m}
                    <div
                    class="mission-item-card"
                    class:claimable={m.status === "achieved"}
                    role="button"
                    tabindex="0"
                    onclick={() => void openMissionDetail(m)}
                    onkeydown={(e) => {
                      if (e.key === "Enter" || e.key === " ") {
                        e.preventDefault();
                        void openMissionDetail(m);
                      }
                    }}
                  >
                      <img src={m.icon || "https://pics.dmm.com/digital/gameplayer/common/default.png"} alt={m.title} class="mission-card-thumb" />
                      <div class="mission-card-content">
                        <div class="mission-labels-row">
                          {#if m.labels.includes("lottery")}
                            <span class="m-badge badge-lottery">{t("lottery")}</span>
                          {/if}
                        </div>
                        <div class="mission-card-title">{m.title}</div>
                        <div class="mission-reward-line">
                          <span class="reward-icon">Ⓜ</span> +{m.m_medal}
                        </div>
                        <div class="mission-footer-line">
                          <span class="mission-status-text">{m.achieved}/{m.requested} {t("clear")}</span>
                          {#if m.expire_at}
                            <span class="mission-deadline-text">{t("mission_deadline", { date: m.expire_at })}</span>
                          {/if}
                        </div>
                      </div>
                    </div>
                  {/each}
                </div>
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
        </div>
      </div>

<style>
.mission-item-card[role="button"] {
    cursor: pointer;
  }

  .mission-item-card[role="button"]:hover {
    border-color: var(--dmm-orange);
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
</style>
