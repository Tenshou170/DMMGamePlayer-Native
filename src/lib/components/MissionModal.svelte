<script lang="ts">
  import { t } from "#lib/i18n.svelte";
  import type { MissionProgressions } from "#lib/types.js";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { modalLayer } from "#lib/modal-stack.svelte";

  let {
    zIndex,
    progressions,
    profileRegistered,
    profileRegistrationUrl,
    medalExchangeUrl,
    medalPassbookUrl,
    onClose,
    onOpenExternalUrl,
    onClaimAll,
    claimingAll,
    canClaimAll,
  }: {
    zIndex: number;
    progressions: MissionProgressions | null;
    profileRegistered: boolean;
    profileRegistrationUrl: string;
    medalExchangeUrl: string;
    medalPassbookUrl: string;
    onClose: () => void;
    onOpenExternalUrl: (url: string) => void;
    onClaimAll: () => void;
    claimingAll: boolean;
    canClaimAll: boolean;
  } = $props();
</script>

<div
  class="dmm-modal-backdrop"
  use:modalLayer={"mission"}
  role="dialog"
  aria-modal="true"
  style="z-index: {zIndex}"
>
  <div class="dmm-download-dialog">
    <div class="dialog-header">
      <span class="dialog-title">{t("games_missions")}</span>
      <Button variant="icon" onclick={onClose}>
        <Icon name="close" label={t("close")} />
      </Button>
    </div>
    <div class="dialog-body">
      {#if !profileRegistered}
        <div class="notices-box">
          <div style="font-weight: bold; font-size: 13px; margin-bottom: 6px;">
            {t("profile_registration_required")}
          </div>
          <p>{t("mission_profile_registration_notice")}</p>
          <Button
            variant="primary"
            fullWidth
            onclick={() => onOpenExternalUrl(profileRegistrationUrl)}
          >
            {t("register_profile")}
          </Button>
        </div>
      {/if}
      {#if progressions}
        <div class="notices-box">
          <div class="mission-progression-heading">
            {t("daily_weekly_missions")}
          </div>
          <p>{t("daily_2", { done: progressions.daily.completed, total: progressions.daily.all })}</p>
          <p>{t("weekly_2", { done: progressions.weekly.completed, total: progressions.weekly.all })}</p>
          <p>{t("monthly_2", { done: progressions.monthly.completed, total: progressions.monthly.all })}</p>
        </div>
      {/if}
      {#if canClaimAll}
        <Button
          variant="primary"
          fullWidth
          disabled={claimingAll}
          onclick={onClaimAll}
        >
          {claimingAll ? t("claiming") : t("claim_all_missions")}
        </Button>
      {/if}
      <Button
        variant="primary"
        fullWidth
        onclick={() => onOpenExternalUrl("https://www.pointclub.dmm.com/exchange")}
      >
        {t("open_the_point_exchange_in")}
      </Button>
      <Button
        variant="primary"
        fullWidth
        onclick={() => onOpenExternalUrl(medalExchangeUrl)}
        style="margin-top: 8px;"
      >
        {t("m_medal_exchange")}
      </Button>
      <Button
        variant="primary"
        fullWidth
        onclick={() => onOpenExternalUrl(medalPassbookUrl)}
        style="margin-top: 8px;"
      >
        {t("m_medal_passbook")}
      </Button>
    </div>
    <div class="dialog-footer">
      <Button variant="secondary" onclick={onClose}>
        {t("close")}
      </Button>
    </div>
  </div>

  <style>
    .mission-progression-heading {
      margin-bottom: 6px;
      color: var(--dmm-orange-ink);
      font-size: 13px;
      font-weight: 700;
    }
  </style>
</div>
