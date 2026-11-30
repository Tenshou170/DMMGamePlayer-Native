<script lang="ts">
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { fade } from "svelte/transition";
  import { t } from "#lib/i18n.svelte";
  import type { HomeGameItem, RotationBanner } from "#lib/types.js";

  let {
    banners = [],
    picks = [],
    recent = [],
    ranking = [],
    loading = false,
    error = null,
    isAdult = false,
    onSearch,
    onOpenBanner,
    onOpenProduct,
    onSeeAll,
    onManageSubscription,
  }: {
    banners: RotationBanner[];
    picks: HomeGameItem[];
    recent: HomeGameItem[];
    ranking: HomeGameItem[];
    loading: boolean;
    error: string | null;
    /** Service the shelves belong to: switching DMM ↔ FANZA cross-fades the page. */
    isAdult?: boolean;
    onSearch: (keyword: string) => void;
    onOpenBanner: (banner: RotationBanner) => void;
    onOpenProduct: (item: HomeGameItem) => void;
    onSeeAll: (section: "picks" | "recent") => void;
    onManageSubscription?: () => void;
  } = $props();

  let draft = $state("");
  let progress = $state<Record<string, number>>({});
  const rows = new Map<string, HTMLDivElement>();

  function submitSearch(event: Event) {
    event.preventDefault();
    onSearch(draft.trim());
  }

  const PAGE_SIZE = 6;
  let pageOffset = $state<Record<string, number>>({});

  function pageRow(id: string, direction: -1 | 1, total: number) {
    const cur = pageOffset[id] ?? 0;
    const maxOffset = Math.max(0, total - PAGE_SIZE);
    pageOffset[id] = Math.min(maxOffset, Math.max(0, cur + direction * PAGE_SIZE));
  }

  const cover = (item: HomeGameItem) => item.image_url ?? "";

  /**
   * A service switch clears the shelves, so `loading && empty` means "the other service's
   * page is on its way". Skeleton shelves hold the layout instead of a one-line "Loading"
   * collapsing the page and then pushing it back open when the data lands.
   */
  let pending = $derived(
    loading &&
      banners.length === 0 &&
      picks.length === 0 &&
      recent.length === 0 &&
      ranking.length === 0
  );
</script>

<div class="sub-view">
  {#if onManageSubscription}
    <div class="sub-external-notice">
      <span>{t("subscription_external_notice")}</span>
      <Button variant="primary" size="sm" onclick={onManageSubscription}>
        {t("open_subscription_site")}
      </Button>
    </div>
  {/if}

  <div class="sub-toolbar">
    <form class="sub-search" onsubmit={submitSearch}>
      <input
        type="search"
        placeholder={t("enter_a_keyword")}
        aria-label={t("enter_a_keyword")}
        bind:value={draft}
      />
      <Button type="submit" variant="icon" size="sm" aria-label={t("search")}>
        <Icon name="search" />
      </Button>
    </form>
  </div>

  {#key `${isAdult}-${pending}`}
  <div class="sub-body" in:fade={{ duration: 180 }}>
  {#if banners.length > 0}
    <div class="sub-hero">
      <div class="hero-main">
        <button
          type="button"
          class="hero-main-img"
          aria-label={banners[0].title}
          onclick={() => onOpenBanner(banners[0])}
        >
          <img src={banners[0].image_url ?? ""} alt={banners[0].title} />
        </button>
        <div class="hero-main-foot">
          <span class="hero-main-title">{banners[0].title}</span>
          <Button variant="secondary" size="sm" onclick={() => onOpenBanner(banners[0])}>
            {t("show_more")}
          </Button>
        </div>
      </div>

      <div class="hero-quad">
        {#each banners.slice(1, 5) as banner, index (`${banner.id}_${index}`)}
          <button
            type="button"
            class="hero-quad-btn"
            aria-label={banner.title}
            onclick={() => onOpenBanner(banner)}
          >
            <img src={banner.image_url ?? banner.thumbnail_url ?? ""} alt={banner.title} />
          </button>
        {/each}
      </div>
    </div>
  {/if}

  {#if error}
    <p class="sub-empty sub-error">{error}</p>
  {:else if pending}
    <div class="sub-skeleton" aria-busy="true" aria-label={t("loading")}>
      <div class="sk-hero">
        <span class="sk-block sk-main"></span>
        <span class="sk-quad">
          <span class="sk-block"></span>
          <span class="sk-block"></span>
          <span class="sk-block"></span>
          <span class="sk-block"></span>
        </span>
      </div>
      {#each [0, 1] as row (row)}
        <div class="sk-shelf">
          <span class="sk-block sk-head"></span>
          <div class="sk-row">
            {#each [0, 1, 2, 3, 4, 5] as card (card)}
              <span class="sk-block sk-card"></span>
            {/each}
          </div>
        </div>
      {/each}
    </div>
  {/if}

  {@render shelf("picks", t("subscription_picks"), picks, false, true)}
  {@render shelf("recent", t("recently_added_subscription_games"), recent, false, true)}
  {@render shelf("ranking", t("subscription_popularity_ranking"), ranking, true, false)}
  </div>
  {/key}

  {#snippet shelf(
    id: string,
    title: string,
    items: HomeGameItem[],
    ranked: boolean,
    showAll: boolean
  )}
    {#if items.length > 0}
      {@const offset = pageOffset[id] ?? 0}
      {@const prog = items.length <= PAGE_SIZE ? 1 : (offset + PAGE_SIZE) / items.length}
      <section class="shelf">
        <div class="shelf-head">
          <h2>{title}</h2>
          {#if showAll}
            <Button
              variant="link"
              size="sm"
              onclick={() => onSeeAll(id === "recent" ? "recent" : "picks")}
            >
              {t("view_all")} &gt;
            </Button>
          {/if}
          <div class="shelf-nav">
            <div class="progress" aria-hidden="true">
              <div class="progress-fill" style={`width:${prog * 100}%`}></div>
            </div>
            <button
              type="button"
              class="nav-btn"
              aria-label={t("previous")}
              onclick={() => pageRow(id, -1, items.length)}
            >
              &lt;
            </button>
            <button
              type="button"
              class="nav-btn"
              aria-label={t("next")}
              onclick={() => pageRow(id, 1, items.length)}
            >
              &gt;
            </button>
          </div>
        </div>

        <div class="shelf-row">
          {#each items.slice(offset, offset + PAGE_SIZE) as item, index (`${item.product_id}_${offset + index}`)}
            <button
              type="button"
              class="shelf-card"
              onclick={() => onOpenProduct(item)}
              title={item.title}
            >
              <span class="card-cover">
                <img class="card-cover-bg" src={cover(item)} alt="" aria-hidden="true" loading="lazy" />
                <img class="card-cover-fg" src={cover(item)} alt={item.title} loading="lazy" />
              </span>
              <span class="card-title">{ranked ? `${offset + index + 1}. ` : ""}{item.title}</span>
            </button>
          {/each}
        </div>
      </section>
    {/if}
  {/snippet}
</div>

<style>
  .sub-view {
    height: 100%;
    overflow-y: auto;
    box-sizing: border-box;
    width: 100%;
    background: var(--dmm-surface);
    padding: 24px 72px 48px;
    /* Reserve the fixed download dock's measured height (custom property from +page). */
    padding-bottom: calc(48px + var(--download-dock-h, 0px));
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: 28px;
  }

  .sub-toolbar {
    display: flex;
    justify-content: flex-end;
  }

  .sub-search {
    display: flex;
    align-items: center;
    height: var(--dmm-control-h);
    width: 320px;
    max-width: 100%;
    padding: 0 4px 0 14px;
    box-sizing: border-box;
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-border-strong);
    border-radius: calc(var(--dmm-control-h) / 2);
  }

  .sub-search input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    font-size: 12px;
    color: var(--dmm-text-main);
  }

  .sub-external-notice {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 14px;
    border-radius: 6px;
    background: var(--dmm-warn-bg);
    border: 1px solid var(--dmm-warn-border);
    color: var(--dmm-warn-text);
    font-size: 12px;
  }

  /* Hero: one large tile and four small ones, matching the official page. */
  .sub-hero {
    display: grid;
    grid-template-columns: minmax(0, 1.32fr) minmax(0, 1fr);
    gap: 10px;
    align-items: stretch;
  }

  .hero-main {
    display: flex;
    flex-direction: column;
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
  }

  .hero-main-img {
    display: block;
    width: 100%;
    aspect-ratio: 16 / 9;
    padding: 0;
    border: none;
    background: var(--dmm-surface-sunken);
    cursor: pointer;
    overflow: hidden;
  }

  .hero-main-img img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .hero-main-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 14px;
    border-top: 1px solid var(--dmm-gray-border);
  }

  .hero-main-title {
    font-size: 13px;
    color: var(--dmm-text-main);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .hero-quad {
    display: grid;
    grid-template-columns: 1fr 1fr;
    grid-template-rows: 1fr 1fr;
    gap: 10px;
  }

  .hero-quad-btn {
    padding: 0;
    border: 1px solid var(--dmm-gray-border);
    background: var(--dmm-surface-sunken);
    overflow: hidden;
    cursor: pointer;
    min-height: 0;
  }

  .hero-quad-btn img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .shelf-head {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 12px;
  }

  .shelf-head h2 {
    margin: 0;
    font-size: 18px;
    font-weight: 500;
    color: var(--dmm-text-main);
  }

  .shelf-nav {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .progress {
    width: 140px;
    height: 2px;
    background: var(--dmm-gray-border);
  }

  .progress-fill {
    height: 2px;
    background: var(--dmm-text-muted);
    transition: width 0.15s linear;
  }

  .nav-btn {
    width: var(--dmm-control-h-sm);
    height: var(--dmm-control-h-sm);
    border: none;
    border-radius: 50%;
    background: var(--dmm-surface-sunken);
    color: var(--dmm-text-main);
    font-size: 12px;
    cursor: pointer;
  }

  .nav-btn:hover {
    background: var(--dmm-surface-sunken);
  }

  .shelf-row {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 16px;
    align-items: start;
  }

  .shelf-card {
    width: 100%;
    padding: 0;
    border: none;
    background: transparent;
    text-align: left;
    cursor: pointer;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .card-cover {
    position: relative;
    display: block;
    width: 100%;
    aspect-ratio: 1 / 1;
    background: var(--dmm-surface-sunken);
    overflow: hidden;
  }

  .card-cover-bg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: blur(12px);
    transform: scale(1.12);
    opacity: 0.75;
    display: block;
  }

  .card-cover-fg {
    position: relative;
    z-index: 1;
    width: 100%;
    height: 100%;
    object-fit: contain;
    display: block;
  }

  .shelf-card:hover .card-cover-fg {
    opacity: 0.92;
  }

  .card-title {
    font-size: 11px;
    line-height: 1.5;
    color: var(--dmm-text-main);
    display: -webkit-box;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    word-break: break-word;
  }

  .sub-empty {
    margin: 0;
    padding: 24px 0;
    font-size: 12px;
    color: var(--dmm-text-muted);
  }

  .sub-error {
    padding: 16px;
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-danger-border);
    color: var(--dmm-danger);
  }

  /* Cross-fading content block: the toolbar and notice stay put while this swaps. */
  .sub-body,
  .sub-skeleton {
    display: flex;
    flex-direction: column;
    gap: 28px;
  }

  .sk-hero {
    display: grid;
    grid-template-columns: minmax(0, 1.32fr) minmax(0, 1fr);
    gap: 10px;
  }

  .sk-main {
    display: block;
    aspect-ratio: 16 / 9;
  }

  .sk-quad {
    display: grid;
    grid-template-columns: 1fr 1fr;
    grid-template-rows: 1fr 1fr;
    gap: 10px;
  }

  .sk-shelf {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .sk-head {
    display: block;
    width: 220px;
    height: 18px;
  }

  .sk-row {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 16px;
  }

  .sk-card {
    display: block;
    aspect-ratio: 1 / 1;
  }

  .sk-block {
    background: var(--dmm-surface-sunken);
    border-radius: 4px;
    animation: sk-pulse 1.2s ease-in-out infinite;
  }

  @keyframes sk-pulse {
    0%,
    100% {
      opacity: 0.45;
    }
    50% {
      opacity: 0.9;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .sk-block {
      animation: none;
      opacity: 0.6;
    }
  }

  @media (max-width: 900px) {
    .sub-hero {
      grid-template-columns: 1fr;
    }
    .sk-hero {
      grid-template-columns: 1fr;
    }
  }
</style>
