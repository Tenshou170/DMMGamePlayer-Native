<script lang="ts">
  import { locale, t } from "#lib/i18n.svelte";
  import type { MissionDetail } from "#lib/types.js";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";

  let {
    missions,
    lockFollowing = false,
    challenging,
    claiming,
    onOpenDetails,
    onChallenge,
    onClaim,
  }: {
    missions: MissionDetail[];
    lockFollowing?: boolean;
    challenging: boolean;
    claiming: boolean;
    onOpenDetails?: (mission: MissionDetail) => void;
    onChallenge: (mission: MissionDetail) => void;
    onClaim: (mission: MissionDetail) => void;
  } = $props();

  function normalizedStatus(status: string): string {
    return status.trim().toLowerCase();
  }

  function isLocked(mission: MissionDetail): boolean {
    return mission.is_locked || ["preparation", "locked"].includes(normalizedStatus(mission.status));
  }

  function isCompleted(mission: MissionDetail): boolean {
    return ["completed", "complete"].includes(normalizedStatus(mission.status));
  }

  function isLockedByPrevious(missions: MissionDetail[], index: number): boolean {
    return (
      lockFollowing &&
      index > 0 &&
      missions.slice(0, index).some((mission) => !isCompleted(mission))
    );
  }

  function statusKey(status: string): string {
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

  function statusClass(status: string): string {
    switch (normalizedStatus(status)) {
      case "achieved":
        return "achieved";
      case "completed":
      case "complete":
        return "completed";
      case "preparation":
      case "locked":
        return "preparation";
      default:
        return "progressing";
    }
  }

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
</script>

{#snippet missionNode(mission: MissionDetail, depth: number, lockedByPrevious = false)}
  {@const locked = isLocked(mission) || lockedByPrevious}
  {@const rewards = rewardParts(mission)}
  <article
    class="mission-step-card"
    class:locked
    class:achieved={statusClass(mission.status) === "achieved"}
    class:completed={statusClass(mission.status) === "completed"}
    style={`--step-depth: ${depth}`}
  >
    <div class="mission-step-card-main">
      {#if mission.icon}
        <img src={mission.icon} alt="" class="mission-step-icon" loading="lazy" />
      {/if}
      <div class="mission-step-info">
        <div class="mission-step-title-row">
          <strong>{mission.title}</strong>
          <span class={`mission-step-status ${statusClass(mission.status)}`}>
            {t(statusKey(mission.status))}
          </span>
        </div>
        {#if mission.requested > 0}
          <div class="mission-step-progress-row">
            <span>{mission.achieved}/{mission.requested} {t("clear")}</span>
            <div
              class="mission-step-progress-track"
              role="progressbar"
              aria-label={t("mission_progress", { done: mission.achieved, total: mission.requested })}
              aria-valuemin={0}
              aria-valuemax={mission.requested}
              aria-valuenow={Math.min(mission.achieved, mission.requested)}
            >
              <span style={`width: ${progressPercent(mission)}%`}></span>
            </div>
          </div>
        {/if}
        {#if rewards.length}
          <div class="mission-step-rewards">
            {#each rewards as reward, index}
              {#if index > 0}<span aria-hidden="true"> / </span>{/if}
              {reward}
            {/each}
          </div>
        {/if}
      </div>
    </div>
    {#if !locked}
      <div class="mission-step-actions">
        {#if onOpenDetails}
          <Button
            variant="icon"
            disabled={challenging || claiming}
            onclick={() => onOpenDetails?.(mission)}
          >
            <Icon name="search" label={t("mission_details")} />
          </Button>
        {/if}
        {#if mission.is_button_visible && mission.link}
          <Button
            variant="secondary"
            size="sm"
            disabled={challenging}
            onclick={() => onChallenge(mission)}
          >
            {challenging ? t("loading_2") : t("mission_challenge")}
          </Button>
        {/if}
        {#if mission.is_claimable}
          <Button
            variant="primary"
            size="sm"
            disabled={claiming}
            onclick={() => onClaim(mission)}
          >
            {claiming ? t("claiming") : t("claim")}
          </Button>
        {/if}
      </div>
    {/if}
    {#if locked}
      <div
        class="mission-step-lock-overlay"
        role="note"
        aria-label={t("mission_unlock_previous_steps")}
        title={t("mission_unlock_previous_steps")}
      >
        <span class="mission-step-lock-icon"><Icon name="lock" size={24} /></span>
        <span class="mission-step-lock-text">{t("mission_unlock_previous_steps")}</span>
      </div>
    {/if}
  </article>
  {#if mission.missions.length}
    <div class="mission-step-children">
      {#each mission.missions as child, index (child.id)}
        {@render missionNode(
          child,
          depth + 1,
          locked || isLockedByPrevious(mission.missions, index),
        )}
      {/each}
    </div>
  {/if}
{/snippet}

<div class="mission-step-tree">
  {#each missions as mission, index (mission.id)}
    {@render missionNode(mission, 0, isLockedByPrevious(missions, index))}
  {/each}
</div>

<style>
  .mission-step-tree {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-width: 0;
  }

  .mission-step-card {
    position: relative;
    display: flex;
    align-items: center;
    gap: 16px;
    min-height: 122px;
    padding: 18px 20px;
    color: var(--dmm-text-main);
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-card);
    box-shadow: var(--dmm-shadow-card);
  }

  .mission-step-card.achieved {
    border-color: var(--dmm-orange);
  }

  .mission-step-card.completed {
    border-color: var(--dmm-success-border);
  }

  .mission-step-card-main {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 18px;
    min-width: 0;
  }

  .mission-step-icon {
    width: 112px;
    height: 112px;
    flex: none;
    object-fit: cover;
    border-radius: 6px;
    background: var(--dmm-surface-sunken);
  }

  .mission-step-info {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }

  .mission-step-title-row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }

  .mission-step-title-row strong {
    font-size: 15px;
    line-height: 1.5;
    overflow-wrap: anywhere;
  }

  .mission-step-status {
    flex: none;
    padding: 2px 8px;
    font-size: 10px;
    font-weight: 700;
    background: var(--dmm-surface-muted);
    border-radius: 999px;
  }

  .mission-step-status.achieved {
    color: var(--dmm-orange-ink);
    background: var(--dmm-warn-bg);
  }

  .mission-step-status.completed {
    color: var(--dmm-success-text);
    background: var(--dmm-success-bg);
  }

  .mission-step-status.preparation {
    color: var(--dmm-text-muted);
  }

  .mission-step-progress-row {
    display: flex;
    align-items: center;
    gap: 12px;
    color: var(--dmm-text-muted);
    font-size: 11px;
  }

  .mission-step-progress-track {
    flex: 1;
    height: 5px;
    overflow: hidden;
    background: var(--dmm-surface-sunken);
    border-radius: 999px;
  }

  .mission-step-progress-track > span {
    display: block;
    height: 100%;
    background: var(--dmm-orange);
    border-radius: inherit;
  }

  .mission-step-rewards {
    color: var(--dmm-orange-ink);
    font-size: 13px;
    font-weight: 700;
  }

  .mission-step-actions {
    display: flex;
    flex: none;
    align-items: center;
    gap: 8px;
  }

  .mission-step-card.locked {
    color: var(--dmm-text-muted);
  }

  .mission-step-lock-overlay {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 12px;
    padding: 12px;
    background: color-mix(in srgb, var(--dmm-surface) 72%, transparent);
    backdrop-filter: saturate(0.35);
    border-radius: inherit;
    pointer-events: none;
  }

  .mission-step-lock-icon {
    display: grid;
    width: 56px;
    height: 56px;
    flex: none;
    place-items: center;
    color: var(--dmm-text-main);
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: 50%;
    box-shadow: var(--dmm-shadow-card);
  }

  .mission-step-lock-text {
    max-width: 360px;
    color: var(--dmm-text-main);
    font-size: 12px;
    font-weight: 700;
    text-align: center;
  }

  .mission-step-children {
    display: flex;
    flex-direction: column;
    gap: 12px;
    margin-left: 24px;
    padding-left: 20px;
    border-left: 3px dashed var(--dmm-gray-border);
  }

  @media (max-width: 680px) {
    .mission-step-card {
      align-items: flex-start;
      padding: 12px;
    }

    .mission-step-card-main {
      align-items: flex-start;
      gap: 12px;
    }

    .mission-step-icon {
      width: 64px;
      height: 64px;
    }

    .mission-step-title-row {
      flex-direction: column;
      gap: 6px;
    }

    .mission-step-actions {
      flex-wrap: wrap;
    }

    .mission-step-children {
      margin-left: 10px;
      padding-left: 10px;
    }
  }
</style>
