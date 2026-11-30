<script lang="ts">
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { t } from "#lib/i18n.svelte";
  import { onMount } from "svelte";
  import { api } from "#lib/api.js";
  import type { AppealCoupon, SpecialCoupon } from "#lib/types.js";
  import { modalLayer, modalZ } from "#lib/modal-stack.svelte";

  let {
    isAdult,
    onClose,
    onOpenExternal,
  }: {
    isAdult: boolean;
    onClose: () => void;
    onOpenExternal: (url: string) => void;
  } = $props();

  type Bucket = "period" | "limited24h";

  let coupons = $state<AppealCoupon[]>([]);
  let specialCoupon = $state<SpecialCoupon | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let tab = $state<Bucket>("period");
  let acquiring = $state<string | null>(null);
  let notice = $state<string | null>(null);

  /**
   * The appeals payload has no period field — only title/explanation text —
   * so the 24時間限定 tab can only be driven by what the server actually writes
   * in those strings. Everything else stays in 期間限定.
   */
  function bucketOf(coupon: AppealCoupon): Bucket {
    const text = `${coupon.title} ${coupon.explanation ?? ""}`;
    return /24\s*時間/.test(text) ? "limited24h" : "period";
  }

  let buckets = $derived({
    period: coupons.filter((c) => bucketOf(c) === "period"),
    limited24h: coupons.filter((c) => bucketOf(c) === "limited24h"),
  });

  async function load() {
    loading = true;
    error = null;
    try {
      const [list, special] = await Promise.all([
        api.getAppealCoupons(null, isAdult),
        api.getSpecialCoupon(isAdult).catch(() => null),
      ]);
      coupons = list.coupons;
      specialCoupon = special;
    } catch (e) {
      error = typeof e === "string" ? e : t("couldn_t_load_coupons");
    } finally {
      loading = false;
    }
  }

  async function acquireSpecial(sc: SpecialCoupon) {
    acquiring = sc.coupon_id;
    notice = null;
    try {
      await api.acquireSpecialCoupon(sc.coupon_id);
      notice = t("coupon_acquired");
      await load();
    } catch (e) {
      notice = typeof e === "string" ? e : t("couldn_t_acquire_the_coupon");
    } finally {
      acquiring = null;
    }
  }

  async function acquire(coupon: AppealCoupon) {
    acquiring = coupon.coupon_id;
    notice = null;
    try {
      const ok = await api.acquireCoupon(coupon.coupon_id);
      notice = ok ? t("coupon_acquired") : t("couldn_t_acquire_the_coupon");
      if (ok) await load();
    } catch (e) {
      notice = typeof e === "string" ? e : t("couldn_t_acquire_the_coupon");
    } finally {
      acquiring = null;
    }
  }

  onMount(load);
</script>

<div class="backdrop" use:modalLayer={"coupons"} style="z-index: {modalZ('coupons')}">
  <div class="dialog">
    <header>
      <span class="title">{t("your_coupons")}</span>
      <Button variant="icon" aria-label={t("close")} onclick={onClose}>
        <Icon name="close" />
      </Button>
    </header>

    <div class="tabs">
      <button type="button" class="tab" class:active={tab === "period"} onclick={() => (tab = "period")}>
        {t("limited_time_coupons")} ({buckets.period.length})
      </button>
      <button
        type="button"
        class="tab"
        class:active={tab === "limited24h"}
        onclick={() => (tab = "limited24h")}
      >
        {t("24_hour_coupons")} ({buckets.limited24h.length})
      </button>
    </div>

    <div class="body">
      {#if notice}
        <p class="notice">{notice}</p>
      {/if}
      {#if specialCoupon}
        {@const sc = specialCoupon}
        <div
          class="special-coupon-card"
          style={sc.banner?.banner_background_image
            ? `background-image: linear-gradient(135deg, rgba(16, 18, 26, 0.86), rgba(16, 18, 26, 0.72)), url(${sc.banner.banner_background_image})`
            : ""}
        >
          {#if sc.banner?.item_url}
            <img class="special-thumb" src={sc.banner.item_url} alt={sc.banner.item_name ?? ""} loading="lazy" />
          {/if}
          <div class="special-info">
            <div class="special-title">
              {#if sc.discount?.discount_rate}
                <span class="discount-pill">-{sc.discount.discount_rate}%</span>
              {:else if sc.discount?.discount_amount}
                <span class="discount-pill">-¥{sc.discount.discount_amount.toLocaleString()}</span>
              {/if}
              <span>{sc.banner?.title || sc.banner?.item_name || sc.coupon_id}</span>
            </div>
            {#if sc.banner?.item_name && sc.banner?.title}
              <div class="special-sub">{sc.banner.item_name}</div>
            {/if}
            {#if sc.banner?.amount != null && sc.banner?.discounted_amount != null}
              <div class="special-prices">
                <span class="old-price">¥{sc.banner.amount.toLocaleString()}</span>
                <span class="new-price">¥{sc.banner.discounted_amount.toLocaleString()}</span>
              </div>
            {/if}
          </div>
          <div class="special-action">
            {#if sc.is_acquired}
              <span class="state acquired">{t("coupon_claimed")}</span>
            {:else}
              <Button
                variant="primary"
                disabled={acquiring === sc.coupon_id}
                onclick={() => acquireSpecial(sc)}
              >
                {acquiring === sc.coupon_id ? t("acquiring") : t("acquire")}
              </Button>
            {/if}
          </div>
        </div>
      {/if}
      {#if loading}
        <p class="muted">{t("loading")}</p>
      {:else if error}
        <p class="error">{error}</p>
        <Button variant="secondary" onclick={load}>{t("retry")}</Button>
      {:else if buckets[tab].length === 0}
        <p class="muted">{t("no_coupons_to_show")}</p>
      {:else}
        <ul class="coupon-list">
          {#each buckets[tab] as coupon (coupon.coupon_id)}
            <li class="coupon-card">
              {#if coupon.image_url}
                <button
                  type="button"
                  class="banner"
                  title={t("open_coupon_details")}
                  onclick={() => coupon.link?.url && onOpenExternal(coupon.link.url)}
                >
                  <img src={coupon.image_url} alt={coupon.title} loading="lazy" />
                </button>
              {/if}
              <div class="content">
                <div class="coupon-title">{coupon.title}</div>
                {#if coupon.explanation}
                  <p class="explanation">{coupon.explanation}</p>
                {/if}
                <div class="actions">
                  {#if coupon.is_acquired}
                    <span class="state acquired">{t("coupon_claimed")}</span>
                  {:else if coupon.is_reached_limit}
                    <span class="state limited">{t("ended_usage_limit_reached")}</span>
                  {:else}
                    <Button
                      variant="primary"
                      disabled={acquiring === coupon.coupon_id}
                      onclick={() => acquire(coupon)}
                    >
                      {acquiring === coupon.coupon_id ? t("acquiring") : t("acquire")}
                    </Button>
                  {/if}
                  {#if coupon.link?.url}
                    <Button
                      variant="secondary"
                      onclick={() => coupon.link?.url && onOpenExternal(coupon.link.url)}
                    >
                      {t("how_to_use")}
                    </Button>
                  {/if}
                </div>
              </div>
            </li>
          {/each}
        </ul>
      {/if}
    </div>

    <footer>
      <Button variant="secondary" onclick={() => onOpenExternal("https://coupon.dmm.com/")}>
        {t("open_coupon_page")}
      </Button>
      <Button variant="secondary" onclick={onClose}>{t("close")}</Button>
    </footer>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: var(--dmm-modal-backdrop);
    display: flex;
    align-items: center;
    justify-content: center;
    /* Layered by modalZ() from lib/modal-stack.svelte.ts. */
  }
  .dialog {
    width: min(720px, 92vw);
    max-height: 86vh;
    display: flex;
    flex-direction: column;
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-dialog);
    box-shadow: var(--dmm-shadow-dialog);
    color: var(--dmm-text-main);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 16px;
    border-bottom: 1px solid var(--dmm-gray-border);
  }
  .title {
    font-size: 14px;
    font-weight: 700;
  }
  .tabs {
    display: flex;
    gap: 8px;
    padding: 10px 16px 0;
    border-bottom: 1px solid var(--dmm-gray-border);
  }
  .tab {
    flex: 1;
    text-align: center;
    border: none;
    background: none;
    padding: 8px 4px 10px;
    font-size: 12px;
    color: var(--dmm-text-muted);
    cursor: pointer;
    border-bottom: 2px solid transparent;
  }
  .tab.active {
    color: var(--dmm-orange-ink);
    font-weight: 700;
    border-bottom-color: var(--dmm-orange);
  }
  .body {
    padding: 12px 16px;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .notice {
    margin: 0;
    padding: 8px 10px;
    border-radius: 4px;
    background: var(--dmm-success-bg);
    color: var(--dmm-success-text);
    font-size: 12px;
  }
  .coupon-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .coupon-card {
    border: 1px solid var(--dmm-gray-border);
    border-radius: 6px;
    overflow: hidden;
  }
  .banner {
    display: block;
    width: 100%;
    padding: 0;
    border: none;
    background: var(--dmm-surface-sunken);
    cursor: pointer;
  }
  .banner img {
    display: block;
    width: 100%;
    height: auto;
  }
  .content {
    padding: 10px 12px 12px;
  }
  .coupon-title {
    font-size: 13px;
    font-weight: 700;
    line-height: 1.4;
  }
  .explanation {
    margin: 6px 0 0;
    font-size: 11px;
    line-height: 1.65;
    color: var(--dmm-text-muted);
    white-space: pre-wrap;
    max-height: 7.2em;
    overflow: auto;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 10px;
    flex-wrap: wrap;
  }
  .state {
    font-size: 11px;
    padding: 5px 10px;
    border-radius: 3px;
  }
  .state.acquired {
    background: var(--dmm-surface-sunken);
    color: var(--dmm-text-muted);
  }
  .state.limited {
    background: var(--dmm-danger-bg);
    color: var(--dmm-danger);
  }
  .muted {
    margin: 0;
    font-size: 12px;
    color: var(--dmm-text-muted);
  }
  .error {
    margin: 0;
    font-size: 12px;
    color: var(--dmm-danger);
  }
  .special-coupon-card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 14px;
    margin-bottom: 12px;
    border: 1px solid var(--dmm-orange);
    border-radius: 6px;
    background: var(--dmm-surface-raised);
    background-size: cover;
    background-position: center;
    color: #fff;
  }
  .special-thumb {
    width: 52px;
    height: 52px;
    border-radius: 4px;
    object-fit: cover;
    flex-shrink: 0;
  }
  .special-info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .special-title {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    font-weight: 700;
    color: var(--dmm-text-main);
  }
  .special-coupon-card[style*="background-image"] .special-title,
  .special-coupon-card[style*="background-image"] .special-sub {
    color: #fff;
  }
  .special-sub {
    font-size: 11px;
    color: var(--dmm-text-muted);
  }
  .special-prices {
    display: flex;
    align-items: baseline;
    gap: 6px;
    font-size: 12px;
  }
  .old-price {
    text-decoration: line-through;
    opacity: 0.7;
  }
  .new-price {
    font-weight: 700;
    color: var(--dmm-orange);
  }
  .discount-pill {
    padding: 1px 6px;
    border-radius: 3px;
    background: var(--dmm-orange);
    color: #fff;
    font-size: 11px;
    font-weight: 700;
  }
  .special-action {
    flex-shrink: 0;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: var(--dmm-control-gap);
    padding: 12px 16px;
    border-top: 1px solid var(--dmm-gray-border);
  }
</style>
