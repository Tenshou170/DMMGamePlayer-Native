<script lang="ts">
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import ThemedSelect from "./ThemedSelect.svelte";
  import { locale, t } from "#lib/i18n.svelte";
  import type { FacetOption, HomeGameItem, StoreFloor } from "#lib/types.js";
  import { accessLabel, actionLabel, gameAccess, platformLabel } from "#lib/gameMeta.js";

  let {
    items = [],
    total = 0,
    page = 1,
    pageCount = 1,
    loading = false,
    keyword = "",
    floor = "home",
    sort = 0,
    pageTitle = null,
    genre = "",
    maker = "",
    playType = "all",
    os = "all",
    genreFacets = [],
    makerFacets = [],
    onSearch,
    onPage,
    onDetail,
    onFilter,
    installedIds = new Set<string>(),
    onAction,
    onManageExternal,
  }: {
    items: HomeGameItem[];
    total: number;
    page: number;
    pageCount: number;
    loading: boolean;
    keyword: string;
    floor: StoreFloor;
    sort?: number;
    pageTitle: string | null;
    genre: string;
    maker: string;
    playType: "all" | "download" | "browser";
    os: "all" | "windows" | "mac";
    genreFacets: FacetOption[];
    makerFacets: FacetOption[];
    onSearch: (patch: {
      keyword?: string;
      floor?: StoreFloor;
      sort?: number;
      genre?: string;
      maker?: string;
    }) => void;
    onPage: (page: number) => void;
    onDetail: (item: HomeGameItem) => void;
    onFilter: (patch: {
      playType?: "all" | "download" | "browser";
      os?: "all" | "windows" | "mac";
    }) => void;
    installedIds: Set<string>;
    onAction: (item: HomeGameItem) => void;
    onManageExternal?: (floor: StoreFloor) => void;
  } = $props();

  let draftKeyword = $state("");
  $effect(() => {
    draftKeyword = keyword;
  });

  const floorLabels: Record<StoreFloor, string> = {
    home: "all",
    free: "free_to_play",
    paid: "paid",
    premium: "subscription",
  };
  const playTypeFilters = [
    { value: "all", label: "all" },
    { value: "download", label: "download_type" },
    { value: "browser", label: "browser" },
  ] as const;
  const osFilters = [
    { value: "all", label: "all" },
    { value: "windows", label: "windows" },
    { value: "mac", label: "macos" },
  ] as const;

  function submitSearch(event: Event) {
    event.preventDefault();
    onSearch({ keyword: draftKeyword });
  }

  // OS is server-filtered; paid-price and play-type filters narrow each loaded page locally.
  let filterActive = $derived(floor === "paid" || playType !== "all");

  /** Premium items arrive with `price: 0`; only paid titles show a price tag. */
  function priceLabel(item: HomeGameItem): string | null {
    if (item.price === null || item.price === undefined) return null;
    return item.price === 0 ? t("free") : `¥${item.price.toLocaleString(locale())}`;
  }

  function localizedPageTitle(raw: string | null): string | null {
    if (!raw) return null;
    const trimmed = raw.trim();
    if (trimmed === "すべての検索結果") return t("all_search_results");
    if (trimmed.endsWith("の検索結果") && trimmed.length > "の検索結果".length) {
      return t("search_results_for", { query: trimmed.slice(0, -"の検索結果".length) });
    }
    return trimmed;
  }

  let displayPageTitle = $derived(localizedPageTitle(pageTitle));
</script>

<div class="catalog">
  {#if (floor === "paid" || floor === "premium") && onManageExternal}
    <div class="catalog-external-notice">
      <span>{t("subscription_external_notice")}</span>
      <Button variant="primary" size="sm" onclick={() => onManageExternal(floor)}>
        {t("open_subscription_site")}
      </Button>
    </div>
  {/if}

  {#if displayPageTitle}
    <div class="catalog-title">{displayPageTitle}</div>
  {/if}

  <div class="catalog-top">
    <div class="catalog-count">
      {#if loading}
        {t("loading")}
      {:else if filterActive}
        {t("showing_of", { total: total.toLocaleString(locale()), shown: items.length })}
      {:else}
        {t("titles", { total: total.toLocaleString(locale()), floor: t(floorLabels[floor]) })}
      {/if}
    </div>
    <form class="catalog-search" onsubmit={submitSearch}>
      <ThemedSelect
        class="floor-select"
        options={Object.entries(floorLabels).map(([value, label]) => ({ value, label: t(label) }))}
        value={floor}
        ariaLabel={t("show")}
        onChange={(value) => onSearch({ floor: value as StoreFloor })}
      />
      <div class="keyword-box">
        <input
          type="search"
          placeholder={t("enter_a_keyword")}
          bind:value={draftKeyword}
        />
        <Button type="submit" variant="icon" size="sm" aria-label={t("search")}>
          <Icon name="search" />
        </Button>
      </div>
    </form>
  </div>

  <div class="catalog-body">
    <div class="catalog-main">
      <div class="catalog-sort-row">
        <ThemedSelect
          class="floor-select"
          options={[
            { value: "default", label: t("new_arrivals") },
            { value: "title", label: t("title_a_z") },
            { value: "popular", label: t("popular") },
          ]}
          value={sort === 1 ? "title" : sort === 2 ? "popular" : "default"}
          ariaLabel={t("sort_options")}
          onChange={(v) => {
            onSearch({ sort: v === "title" ? 1 : v === "popular" ? 2 : 0 });
          }}
        />
      </div>
      {#if items.length === 0 && loading}
        <div class="grid catalog-skeleton" aria-busy="true" aria-label={t("loading")}>
          {#each [0, 1, 2, 3, 4, 5, 6, 7, 8, 9] as card (card)}
            <div class="sk-card">
              <span class="sk-block sk-thumb"></span>
              <span class="sk-block sk-line"></span>
              <span class="sk-block sk-line short"></span>
            </div>
          {/each}
        </div>
      {:else if items.length === 0}
        <p class="empty">{t("no_matching_games_found")}</p>
      {:else}
        <div class="grid">
          {#each items as item, index (`${item.product_id}_${index}`)}
            <div class="card" data-ctx="store" data-pid={item.product_id}>
              <button type="button" class="card-open" onclick={() => onDetail(item)}>
                <div class="thumb">
                  <img src={item.image_url || ""} alt={item.title} loading="lazy" />
                  <span class="thumb-badge">{t(accessLabel(gameAccess(item)))}</span>
                </div>
                <div class="title" title={item.title}>{item.title}</div>
                <div class="platform">{t(platformLabel(item))}</div>
                {#if priceLabel(item)}
                  <div class="price-row">
                    <span class="price">{priceLabel(item)}</span>
                    {#if item.discount_rate}
                      <span class="discount">-{item.discount_rate}%</span>
                    {/if}
                  </div>
                {/if}
              </button>
            </div>
          {/each}
        </div>
      {/if}

      {#if filterActive}
        <p class="filter-hint">
          {t("filters_apply_to_each_page", { n: items.length })}
        </p>
      {/if}

      {#if pageCount > 1}
        <div class="pager">
          <button type="button" disabled={page <= 1 || loading} onclick={() => onPage(1)}>
            {t("first")}
          </button>
          <button type="button" disabled={page <= 1 || loading} onclick={() => onPage(page - 1)}>
            {t("previous")}
          </button>
          <input
            class="page-input"
            type="number"
            min="1"
            max={pageCount}
            value={page}
            aria-label={t("page")}
            onchange={(event) => {
              const next = Math.min(
                pageCount,
                Math.max(1, Number(event.currentTarget.value) || 1)
              );
              if (next !== page) onPage(next);
            }}
          />
          <span class="page-total">/ {pageCount}</span>
          <button
            type="button"
            disabled={page >= pageCount || loading}
            onclick={() => onPage(page + 1)}
          >
            {t("next")}
          </button>
          <button
            type="button"
            disabled={page >= pageCount || loading}
            onclick={() => onPage(pageCount)}
          >
            {t("last")}
          </button>
        </div>
      {/if}
    </div>

    <aside class="filters">
      <div class="filters-head">
        <span>{t("filter")}</span>
        <Button
          variant="link"
          size="sm"
          onclick={() => {
            onSearch({ genre: "", maker: "", keyword: "" });
          }}
        >
          {t("clear")}
        </Button>
      </div>

      <details class="filter-section" open>
        <summary>{t("play_type")}</summary>
        {#each playTypeFilters as { value, label } (value)}
          <label class="radio-row">
            <input
              type="radio"
              name="playType"
              {value}
              checked={playType === value}
              onchange={() => onFilter({ playType: value as "all" | "download" | "browser" })}
            />
            <span class:active={playType === value}>{t(label)}</span>
          </label>
        {/each}
      </details>

      <details class="filter-section" open>
        <summary>{t("supported_os")}</summary>
        {#each osFilters as { value, label } (value)}
          <label class="radio-row">
            <input
              type="radio"
              name="targetOs"
              {value}
              checked={os === value}
              onchange={() => onFilter({ os: value as "all" | "windows" | "mac" })}
            />
            <span class:active={os === value}>{t(label)}</span>
          </label>
        {/each}
      </details>

      {#if genreFacets.length > 0}
        <details class="filter-section" open>
          <summary>{t("genre")}</summary>
          {#each genreFacets as facet (facet.value)}
            <label class="check-row">
              <input
                type="checkbox"
                checked={genre === facet.value}
                onchange={() => onSearch({ genre: genre === facet.value ? "" : facet.value })}
              />
              <span>{facet.label}</span>
            </label>
          {/each}
        </details>
      {/if}

      {#if makerFacets.length > 0}
        <details class="filter-section">
          <summary>{t("publisher")}</summary>
          {#each makerFacets.slice(0, 12) as facet (facet.value)}
            <label class="check-row">
              <input
                type="checkbox"
                checked={maker === facet.value}
                onchange={() => onSearch({ maker: maker === facet.value ? "" : facet.value })}
              />
              <span>{facet.label}</span>
            </label>
          {/each}
        </details>
      {/if}

      {#if genre || maker}
        <div class="active-filters">
          {#if genre}
            <button type="button" onclick={() => onSearch({ genre: "" })}>× {genre}</button>
          {/if}
          {#if maker}
            <button type="button" onclick={() => onSearch({ maker: "" })}>× {maker}</button>
          {/if}
        </div>
      {/if}
    </aside>
  </div>
</div>

<style>
  .catalog {
    padding: 24px 48px 40px;
    /* Reserve the fixed download dock's measured height (custom property from +page). */
    padding-bottom: calc(40px + var(--download-dock-h, 0px));
    overflow-y: auto;
    height: 100%;
    background: var(--dmm-surface);
    box-sizing: border-box;
  }

  .catalog-external-notice {
    max-width: 1120px;
    margin: 0 auto 14px;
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

  .catalog-top {
    max-width: 1120px;
    margin: 0 auto 14px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
  }

  .catalog-sort-row {
    margin-bottom: 12px;
  }

  .catalog-count {
    font-size: 13px;
    color: var(--dmm-text-main);
  }

  .catalog-search {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .keyword-box {
    display: flex;
    align-items: center;
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-border-strong);
    border-radius: calc(var(--dmm-control-h) / 2);
    padding: 0 4px 0 14px;
    height: var(--dmm-control-h);
    width: 320px;
  }

  .keyword-box input {
    border: none;
    outline: none;
    flex: 1;
    min-width: 0;
    font-size: 12px;
    background: transparent;
    color: var(--dmm-text-main);
  }

  .catalog-body {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 250px;
    gap: 24px;
    align-items: start;
  }

  .catalog-main {
    min-width: 0;
  }

  .catalog-title {
    margin-bottom: 10px;
    font-size: 20px;
    font-weight: 500;
    color: var(--dmm-text-main);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 18px 14px;
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .card-open {
    background: transparent;
    border: none;
    padding: 0;
    text-align: left;
    cursor: pointer;
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .thumb-badge {
    position: absolute;
    top: 4px;
    left: 4px;
    background: rgba(0, 0, 0, 0.66);
    color: #fff;
    font-size: 9px;
    font-weight: 700;
    padding: 1px 5px;
    border-radius: 2px;
  }

  .thumb {
    position: relative;
    width: 100%;
    aspect-ratio: 1 / 1;
    overflow: hidden;
    background: var(--dmm-surface-sunken);
  }

  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .card:hover .thumb img {
    opacity: 0.9;
  }

  .title {
    font-size: 11px;
    color: var(--dmm-text-main);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .platform {
    font-size: 10px;
    color: var(--dmm-text-muted);
  }

  .pager {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 12px;
    margin-top: 20px;
    font-size: 12px;
    color: var(--dmm-text-muted);
  }

  .pager button {
    height: var(--dmm-control-h-sm);
    border: 1px solid var(--dmm-border-strong);
    background: var(--dmm-surface);
    border-radius: var(--dmm-control-radius);
    padding: 0 14px;
    font-size: 12px;
    cursor: pointer;
  }

  .page-input {
    width: 60px;
    height: var(--dmm-control-h-sm);
    border: 1px solid var(--dmm-border-strong);
    border-radius: var(--dmm-control-radius);
    padding: 0 6px;
    font-size: 12px;
    text-align: center;
  }

  .page-total {
    margin-left: -6px;
  }

  .pager button:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .empty {
    font-size: 13px;
    color: var(--dmm-text-muted);
    padding: 24px 0;
  }

  .sk-card {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .sk-thumb {
    aspect-ratio: 1 / 1;
  }

  .sk-line {
    height: 11px;
  }

  .sk-line.short {
    width: 45%;
  }

  .sk-block {
    display: block;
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

  .filters {
    background: var(--dmm-surface);
    border-left: 1px solid var(--dmm-gray-border);
    padding: 4px 0 8px 18px;
    font-size: 12px;
    color: var(--dmm-text-main);
  }

  .filters-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    border-bottom: 1px solid var(--dmm-gray-border);
    padding: 8px 0 10px;
    font-weight: 600;
  }

  .filters .filter-section {
    border-bottom: 1px solid var(--dmm-gray-border);
    padding: 12px 0;
  }

  .filters .filter-section summary {
    margin: 0 0 8px;
    font-size: 12px;
    font-weight: 600;
    color: var(--dmm-text-main);
    cursor: pointer;
    user-select: none;
  }

  .radio-row,
  .check-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 0;
    cursor: pointer;
    line-height: 1.4;
  }

  .radio-row input,
  .check-row input {
    margin: 0;
  }

  .radio-row span,
  .check-row span {
    font-size: 12px;
    color: var(--dmm-text-muted);
  }

  .radio-row span.active {
    color: var(--dmm-text-main);
    font-weight: 600;
  }

  .price-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .price {
    font-size: 11px;
    font-weight: 600;
    color: var(--dmm-text-main);
  }

  .discount {
    padding: 0 4px;
    border-radius: 2px;
    background: var(--dmm-action-bg);
    color: var(--dmm-action-text);
    font-size: 9px;
    line-height: 1.6;
  }

  .filter-hint {
    margin: 20px 0 0;
    font-size: 11px;
    color: var(--dmm-text-muted);
    text-align: center;
  }

  .active-filters {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding-top: 12px;
  }

  .active-filters button {
    border: 1px solid var(--dmm-orange);
    color: var(--dmm-orange-ink);
    background: var(--dmm-surface);
    border-radius: 12px;
    padding: 3px 10px;
    font-size: 11px;
    cursor: pointer;
  }

  @media (max-width: 1100px) {
    .grid {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
  }
</style>
