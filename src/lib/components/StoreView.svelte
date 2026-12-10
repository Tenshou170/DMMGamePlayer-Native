<script lang="ts">
  import { api } from "#lib/api.js";
  import { gamesNewsUrl } from "#lib/dmm-link-router.js";
  import { accessLabel, gameAccess, rankGaugePercent } from "#lib/gameMeta.js";
  import { formatDmmComment } from "#lib/html.js";
  import { locale, t } from "#lib/i18n.svelte";
  import type {
    GameItem,
    GenericBanner,
    HomeGameItem,
    RecentlyCheckedGame,
    StoreTopBanners,
    UserRankInfo,
    UserSession,
  } from "#lib/types.js";
  import Button from "./Button.svelte";

  let {
    userSession = $bindable(),
    searchQuery = $bindable(),
    activeHeroIndex = $bindable(0),
    heroVideoEl = $bindable(null),
    heroMediaReady = $bindable(false),
    newReleaseStart = $bindable(0),
    games,
    recentGames,
    userRank,
    genericBanners,
    isAdultMode,
    staleNotice,
    storeBanners,
    heroVolume,
    heroMuted,
    newReleases,
    prerelease,
    preRegistrationBusyId,
    recommendGames,
    newItems,
    newItemsFloor,
    freePopularRanking,
    freeStartRanking,
    premiumRanking,
    premiumRecent,
    onSelectTab,
    onOpenNotifications,
    onOpenExternalUrl,
    onShowPurchaseDisabled,
    onOpenInternalProduct,
    onReload,
    onSearchCatalog,
    onStopHeroTimer,
    onStartHeroTimer,
    onPrevHero,
    onNextHero,
    onToggleHeroMute,
    onSetHeroVolume,
    onHandleBannerNavigation,
    onOpenDetail,
    onOpenDmmLink,
    onPreRegisterGame,
    onLoadNewItems,
    onOpenPremiumCatalog,
  }: {
    userSession: UserSession;
    searchQuery: string;
    activeHeroIndex: number;
    heroVideoEl: HTMLVideoElement | null;
    heroMediaReady: boolean;
    newReleaseStart: number;
    games: GameItem[];
    recentGames: RecentlyCheckedGame[];
    userRank: UserRankInfo | null;
    genericBanners: GenericBanner[];
    isAdultMode: boolean;
    staleNotice: { label: string; at: number } | null;
    storeBanners: StoreTopBanners;
    heroVolume: number;
    heroMuted: boolean;
    newReleases: HomeGameItem[];
    prerelease: HomeGameItem[];
    preRegistrationBusyId: string | null;
    recommendGames: HomeGameItem[];
    newItems: HomeGameItem[];
    newItemsFloor: "free" | "paid";
    freePopularRanking: HomeGameItem[];
    freeStartRanking: HomeGameItem[];
    premiumRanking: HomeGameItem[];
    premiumRecent: HomeGameItem[];
    onSelectTab: (tab: "mygames" | "mypage" | "mission" | "gamelist") => void;
    onOpenNotifications: () => void;
    onOpenExternalUrl: (url: string | null) => void;
    onShowPurchaseDisabled: () => void;
    onOpenInternalProduct: (
      productId: string,
      isAdult: boolean,
      title?: string | null,
      image?: string | null
    ) => void;
    onReload: () => void;
    onSearchCatalog: (keyword: string) => void;
    onStopHeroTimer: () => void;
    onStartHeroTimer: () => void;
    onPrevHero: () => void;
    onNextHero: () => void;
    onToggleHeroMute: () => void;
    onSetHeroVolume: (event: Event) => void;
    onHandleBannerNavigation: (
      linkUrl: string | null,
      title?: string | null,
      image?: string | null
    ) => void;
    onOpenDetail: (item: HomeGameItem) => void;
    onOpenDmmLink: (raw: string | null, title?: string | null, image?: string | null) => void;
    onPreRegisterGame: (item: HomeGameItem) => void;
    onLoadNewItems: (floor: "free" | "paid") => void;
    onOpenPremiumCatalog: () => void;
  } = $props();
</script>

<div class="store-top-layout">
  <!-- Left Sidebar (Width: 230px) -->
  <aside class="store-left-sidebar">
    <!-- Widget 1: My Game Quick Card -->
    <div class="white-sidebar-card mygame-quick-widget">
      <div class="card-head-row">
        <span class="card-head-title">{t("my_games")}</span>
        <Button variant="link" size="sm" onclick={onOpenNotifications}>
          {t("news_from_your_games")}
        </Button>
      </div>
      {#if games.length > 0}
        <div class="quick-games-grid">
          {#each games.slice(0, 2) as g}
            <button
              type="button"
              class="quick-game-item"
              onclick={() => onSelectTab("mygames")}
              title={g.title}
            >
              <div class="quick-game-thumb-box">
                <img
                  src={g.package_image_url || "/dmm-assets/images/games_logo.png"}
                  alt={g.title}
                  class="quick-game-icon-img"
                />
              </div>
              <span class="quick-game-item-title">{g.title}</span>
            </button>
          {/each}
        </div>
        <div class="quick-mygames-nav-wrap">
          <Button variant="primary" fullWidth onclick={() => onSelectTab("mygames")}>
            {t("my_games_2")}
          </Button>
        </div>
      {:else}
        <div class="quick-empty-text">{t("no_games")}</div>
      {/if}
    </div>

    <!-- Widget 2: DMM Points Card -->
    <div class="white-sidebar-card points-widget">
      <div class="card-head-row">
        <span class="card-head-title">{t("dmm_points")}</span>
        <Button
          variant="link"
          size="sm"
          onclick={() => onOpenExternalUrl("https://www.pointclub.dmm.com/#achievement")}
        >
          {t("history_expiry")}
        </Button>
      </div>
      <div class="points-number-row">
        <span class="points-big">{userSession.point ?? 0}</span>
        <span class="points-unit">pt</span>
        <div class="points-refresh-wrap">
          <Button
            variant="link"
            size="sm"
            onclick={async () => {
              userSession = await api.refreshUserInfo();
            }}
          >
            {t("refresh")}
          </Button>
        </div>
        <Button variant="primary" size="sm" onclick={onShowPurchaseDisabled}>
          {t("top_up")}
        </Button>
      </div>
    </div>

    <!-- Widget 3: GAMES Rank Card -->
    <div class="white-sidebar-card rank-widget">
      <div class="card-head-row">
        <span class="card-head-title">{t("games_rank")}</span>
        <Button variant="link" size="sm" onclick={() => onSelectTab("mypage")}>
          {t("details")}
        </Button>
      </div>
      {#if userRank}
        <div class="rank-live-row">
          {#if userRank.current_rank.image_url}
            <img src={userRank.current_rank.image_url} alt="" class="rank-badge-img" />
          {/if}
          <span class="rank-live-name">{userRank.current_rank.name}</span>
        </div>
        <div
          class="rank-gauge-track"
          role="progressbar"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(rankGaugePercent(userRank))}
        >
          <div class="rank-gauge-fill" style={`width:${rankGaugePercent(userRank)}%`}></div>
        </div>
        <div class="rank-subtext">{userRank.text_message}</div>
        <div class="rank-gr-row">
          <span>{t("gr_points")}</span>
          <span class="gr-num">{userRank.available_games_rank_point}</span>
        </div>
      {:else}
        <div class="rank-subtext">{t("could_not_load_rank_information")}</div>
      {/if}
    </div>

    <!-- Widget 4: Free Points Mission Promo -->
    <div class="white-sidebar-card mission-cta-card">
      <div class="card-head-row">
        <span class="card-head-title">{t("earn_points_for_free")}</span>
      </div>
      <Button variant="primary" fullWidth onclick={() => onSelectTab("mission")}>
        {t("games_missions_2")}
      </Button>
    </div>

    <!-- Widget: 最近チェックしたゲーム (official sidebar block) -->
    {#if recentGames.length > 0}
      <div class="white-sidebar-card">
        <div class="card-head-row">
          <span class="card-head-title">{t("recently_viewed")}</span>
        </div>
        <ul class="recent-checked-list">
          {#each recentGames as g, index (`${g.product_id}_${index}`)}
            <li>
              <button
                type="button"
                class="recent-checked-row"
                onclick={() =>
                onOpenInternalProduct(g.product_id, g.is_adult, g.title, g.image_url)}
              >
                <img src={g.image_url ?? ""} alt={g.title} loading="lazy" />
                <span class="recent-checked-meta">
                  <span class="recent-checked-title">{g.title}</span>
                </span>
              </button>
            </li>
          {/each}
        </ul>
      </div>
    {/if}

    <!-- Widget 5: Announcements -->
    <div class="white-sidebar-card news-list-card">
      <div class="card-head-row">
        <span class="card-head-title">{t("news_from_games")}</span>
      </div>
      <ul class="dmm-news-ul">
        <li>
          <Button
            variant="link"
            size="sm"
            align="start"
            fullWidth
            onclick={() => onOpenExternalUrl(gamesNewsUrl(isAdultMode, "account-sharing"))}
          >
            {t("about_account_sharing_and_trading")}
          </Button>
        </li>
        <li>
          <Button
            variant="link"
            size="sm"
            align="start"
            fullWidth
            onclick={() => onOpenExternalUrl(gamesNewsUrl(isAdultMode, "refunds"))}
          >
            {t("refunds_for_discontinued_services")}
          </Button>
        </li>
        <li>
          <Button
            variant="link"
            size="sm"
            align="start"
            fullWidth
            onclick={() => onOpenExternalUrl(gamesNewsUrl(isAdultMode, "maintenance"))}
          >
            {t("maintenance_and_outage_info")}
          </Button>
        </li>
        <li>
          <Button
            variant="link"
            size="sm"
            align="start"
            fullWidth
            onclick={() => onOpenExternalUrl(gamesNewsUrl(isAdultMode, "chip-charge"))}
          >
            {t("top_up_game_chips")}
          </Button>
        </li>
        <li>
          <Button
            variant="link"
            size="sm"
            align="start"
            fullWidth
            onclick={() => onOpenExternalUrl(gamesNewsUrl(isAdultMode, "subscription"))}
          >
            {t("subscription_list")}
          </Button>
        </li>
      </ul>
    </div>

    <!-- 汎用バナー (POST /v5/genericbanner, placement=storeTopLeft) -->
    {#if genericBanners.length > 0}
      <section class="generic-banner-strip">
        {#each genericBanners as banner, index (`${banner.id}_${index}`)}
          {@const img = banner.transition?.src ?? banner.background_image}
          {#if img}
            <button
              type="button"
              class="generic-banner"
              onclick={() => onOpenExternalUrl(banner.transition?.link_page?.url ?? null)}
            >
              <img src={img} alt={banner.transition?.alt ?? ""} loading="lazy" />
            </button>
          {/if}
        {/each}
      </section>
    {/if}
  </aside>

  <!-- Right Main Showcase Viewport -->
  <main class="store-showcase-viewport">
    {#if staleNotice}
      <div class="stale-banner">
        {t("offline_is_cached_as_of", {
          label: staleNotice.label,
          time: new Date(staleNotice.at).toLocaleString(locale()),
        })}
        <button type="button" class="stale-retry" onclick={onReload}>{t("reload")}</button>
      </div>
    {/if}

    <!-- Top Right Search Box -->
    <form
      class="store-search-bar-wrap"
      onsubmit={(e) => {
        e.preventDefault();
        onSearchCatalog(searchQuery);
      }}
    >
      <input
        type="text"
        class="store-keyword-input"
        placeholder={t("enter_a_keyword")}
        bind:value={searchQuery}
      />
      <button type="submit" class="store-search-icon-btn" title={t("search")}>
        <svg viewBox="0 0 24 24" width="16" height="16" fill="#ffffff">
          <path
            d="M15.5 14h-.79l-.28-.27A6.471 6.471 0 0016 9.5 6.5 6.5 0 109.5 16c1.61 0 3.09-.59 4.23-1.57l.27.28v.79l5 4.99L20.49 19l-4.99-5zm-6 0C7.01 14 5 11.99 5 9.5S7.01 5 9.5 5 14 7.01 14 9.5 11.99 14 9.5 14z"
          />
        </svg>
      </button>
    </form>

    <!-- Main Carousel Hero Banner -->
    {#if storeBanners.movie_banners.length > 0}
      {@const currentMovie = storeBanners.movie_banners[activeHeroIndex]}
      <div
        class="store-hero-carousel-block"
        role="region"
        aria-label={t("store_feature_banners")}
        onmouseenter={onStopHeroTimer}
        onmouseleave={onStartHeroTimer}
      >
        <div class="hero-stage">
          <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
          <div
            class="hero-stage-inner"
            role="button"
            tabindex="0"
            onclick={() =>
              onHandleBannerNavigation(
                currentMovie.link_url,
                currentMovie.display_title || currentMovie.game_title,
                null
              )}
            onkeydown={(e) => {
              if (e.key === "Enter")
                onHandleBannerNavigation(
                  currentMovie.link_url,
                  currentMovie.display_title || currentMovie.game_title,
                  null
                );
            }}
          >
            {#if currentMovie.sub_banner_image}
              <div class="hero-left-panel">
                <img src={currentMovie.sub_banner_image} alt="" class="hero-sub-banner-img" />
              </div>
            {/if}

            <div class="hero-right-panel">
              <div class="hero-media-box" class:ready={heroMediaReady}>
                {#key activeHeroIndex}
                  {#if currentMovie.video_src}
                    <video
                      bind:this={heroVideoEl}
                      src={currentMovie.video_src}
                      class="hero-video"
                      autoplay
                      loop
                      muted
                      playsinline
                      oncanplay={() => (heroMediaReady = true)}
                      onloadeddata={() => (heroMediaReady = true)}
                      onerror={() => (heroMediaReady = true)}
                    ></video>
                  {:else if currentMovie.list_banner_image}
                    <img
                      src={currentMovie.list_banner_image}
                      alt={currentMovie.display_title}
                      class="hero-image"
                      onload={() => (heroMediaReady = true)}
                      onerror={() => (heroMediaReady = true)}
                    />
                  {/if}
                {/key}

                <div class="hero-media-loading" class:is-hidden={heroMediaReady} aria-hidden="true">
                  <span class="hero-loading-spinner"></span>
                </div>

                {#if currentMovie.video_src}
                  <div class="hero-audio">
                    <button
                      type="button"
                      class="hero-audio-btn"
                      class:muted={heroMuted}
                      title={heroMuted ? t("unmute") : t("mute")}
                      aria-label={heroMuted ? t("unmute") : t("mute")}
                      aria-pressed={heroMuted}
                      onclick={(e) => {
                        e.stopPropagation();
                        onToggleHeroMute();
                      }}
                    >
                      <svg viewBox="0 0 24 24" width="18" height="18" fill="currentColor" aria-hidden="true">
                        <path d="M4 9v6h4l5 4V5L8 9H4z" />
                        <path d="M16.5 8.5a5 5 0 0 1 0 7v-1.7a3.3 3.3 0 0 0 0-3.6z" />
                        <path d="M18.7 5.3a8.5 8.5 0 0 1 0 13.4v-1.9a6.6 6.6 0 0 0 0-9.6z" />
                      </svg>
                      <svg viewBox="0 0 24 24" width="18" height="18" fill="currentColor" aria-hidden="true">
                        <path d="M4 9v6h4l5 4V5L8 9H4z" />
                        <path
                          d="m16.2 9.2-1.4 1.4 1.6 1.6-1.6 1.6 1.4 1.4 1.6-1.6 1.6 1.6 1.4-1.4-1.6-1.6 1.6-1.6-1.4-1.4-1.6 1.6z"
                        />
                      </svg>
                    </button>
                    <input
                      type="range"
                      class="hero-audio-slider"
                      min="0"
                      max="1"
                      step="0.05"
                      value={heroVolume}
                      style={`--range-progress:${heroVolume * 100}%`}
                      aria-label={t("volume")}
                      onclick={(e) => e.stopPropagation()}
                      oninput={onSetHeroVolume}
                    />
                  </div>
                {/if}
              </div>
            </div>
          </div>

          <button
            type="button"
            class="hero-nav-arrow-btn prev"
            onclick={(e) => {
              e.stopPropagation();
              onPrevHero();
            }}
            title={t("previous")}
          >
            ‹
          </button>
          <button
            type="button"
            class="hero-nav-arrow-btn next"
            onclick={(e) => {
              e.stopPropagation();
              onNextHero();
            }}
            title={t("next")}
          >
            ›
          </button>
        </div>

        <div class="hero-strip-row">
          {#each storeBanners.movie_banners.slice(0, 6) as item, idx}
            <button
              type="button"
              class="hero-strip-thumb"
              class:active={idx === activeHeroIndex}
              onclick={() => (activeHeroIndex = idx)}
              title={item.display_title}
            >
              <img
                src={item.list_banner_image || item.thumbnail_image || ""}
                alt={item.display_title}
              />
            </button>
          {/each}
        </div>
      </div>
    {/if}

    <!-- 4 Event Campaign Banners Directly Below Carousel -->
    {#if storeBanners.image_banners.length > 0}
      <div class="store-event-banners-grid">
        {#each storeBanners.image_banners.slice(0, 4) as banner}
          <button
            type="button"
            class="event-banner-card"
            title={banner.title}
            onclick={() => onHandleBannerNavigation(banner.link_url, banner.title, banner.thumbnail)}
          >
            <img src={banner.thumbnail} alt={banner.title} loading="lazy" />
          </button>
        {/each}
      </div>
    {/if}

    <!-- おすすめの新着ゲーム -->
    {#if newReleases.length > 0}
      {@const shelf = newReleases.slice(newReleaseStart, newReleaseStart + 8)}
      <section class="newrelease-shelf">
        <div class="nr-head-row">
          <h2 class="nr-heading">{t("recommended_new_games")}</h2>
          <button type="button" class="nr-see-all" onclick={() => onSelectTab("gamelist")}>
            {t("view_all")} <span aria-hidden="true">›</span>
          </button>
          <div class="nr-slider">
            <div class="nr-slider-track">
              <div
                class="nr-slider-fill"
                style={`width: ${Math.min(100, ((newReleaseStart + 8) / newReleases.length) * 100)}%`}
              ></div>
            </div>
            <button
              type="button"
              class="nr-arrow"
              aria-label={t("previous")}
              disabled={newReleaseStart === 0}
              onclick={() => (newReleaseStart = Math.max(0, newReleaseStart - 4))}
            >
              ‹
            </button>
            <button
              type="button"
              class="nr-arrow"
              aria-label={t("next")}
              disabled={newReleaseStart + 8 >= newReleases.length}
              onclick={() =>
                (newReleaseStart = Math.min(Math.max(0, newReleases.length - 1), newReleaseStart + 4))}
            >
              ›
            </button>
          </div>
        </div>

        <div class="nr-featured-grid">
          {#each shelf.slice(0, 2) as item, index (`${item.product_id}_${index}`)}
            <article class="nr-featured">
              <button type="button" class="nr-cover-btn" onclick={() => onOpenDetail(item)}>
                {#if item.release_date}
                  {@const d = item.release_date.split(" ")}
                  <span class="nr-date"><span>{d[0]}</span>{#if d[1]}<em>{d[1]}</em>{/if}</span>
                {/if}
                <img src={item.image_url ?? ""} alt={item.title} loading="lazy" />
              </button>
              <div class="nr-body">
                <button type="button" class="nr-title" onclick={() => onOpenDetail(item)}>
                  {item.title}
                </button>
                {#if item.comment}
                  <div class="nr-intro">{@html formatDmmComment(item.comment)}</div>
                {/if}
                {#if item.maker}<p class="nr-maker">{item.maker}</p>{/if}
                <div class="nr-more-wrap">
                  <Button variant="primary" onclick={() => onOpenDetail(item)}>
                    {t("show_more")}
                  </Button>
                </div>
              </div>
            </article>
          {/each}
        </div>

        {#if shelf.length > 2}
          <div class="nr-strip">
            {#each shelf.slice(2) as item, index (`${item.product_id}_${index}`)}
              <button type="button" class="nr-small" onclick={() => onOpenDetail(item)}>
                <span class="nr-small-thumb">
                  <img src={item.image_url ?? ""} alt={item.title} loading="lazy" />
                  {#if gameAccess(item) !== "free"}
                    <span class="nr-type-badge">{t(accessLabel(gameAccess(item)))}</span>
                  {/if}
                  {#if item.release_date}
                    {@const d = item.release_date.split(" ")}
                    <span class="nr-date nr-date-small">
                      <span>{d[0]}</span>{#if d[1]}<em>{d[1]}</em>{/if}
                    </span>
                  {/if}
                </span>
                <span class="nr-small-title">{item.title}</span>
              </button>
            {/each}
          </div>
        {/if}
      </section>
    {/if}

    <!-- 事前登録受付中ゲーム -->
    {#if prerelease.length > 0}
      <section class="prerelease-section">
        <div class="nr-head-row">
          <h2 class="nr-heading">{t("games_accepting_pre_registration")}</h2>
        </div>
        <div class="prerelease-grid">
          {#each prerelease.slice(0, 9) as item, index (`${item.product_id}_${index}`)}
            <div class="prerelease-card-shell">
              <button
                type="button"
                class="prerelease-card"
                onclick={() => onOpenDmmLink(item.link_url ?? null, item.title, item.image_url ?? null)}
              >
                <span class="prerelease-thumb">
                  <img src={item.image_url ?? ""} alt={item.title} loading="lazy" />
                  {#if item.tags[0]}
                    <span class="prerelease-tag" class:release-soon={item.tags[0] === "リリース直前"}>
                      {item.tags[0] === "リリース直前" ? t("releasing_soon") : item.tags[0]}
                    </span>
                  {/if}
                </span>
                <span class="prerelease-date">{item.release_date ?? ""}</span>
                <span class="prerelease-title">{item.title}</span>
              </button>
              {#if item.product_id}
                {#if games.some((game) => game.product_id === item.product_id && game.is_pre_registered)}
                  <span class="preregistered-status">{t("pre_registered")}</span>
                {:else}
                  <Button
                    variant="primary"
                    size="sm"
                    fullWidth
                    disabled={preRegistrationBusyId !== null}
                    onclick={() => onPreRegisterGame(item)}
                  >
                    {preRegistrationBusyId === item.product_id
                      ? t("registering_pre_registration")
                      : t("pre_register_game")}
                  </Button>
                {/if}
              {/if}
            </div>
          {/each}
        </div>
      </section>
    {/if}

    <!-- おすすめ -->
    {#if recommendGames.length > 0}
      <section class="newrelease-shelf">
        <div class="nr-head-row">
          <h2 class="nr-heading">{t("recommended")}</h2>
        </div>
        <div class="nr-strip">
          {#each recommendGames.slice(0, 6) as item, index (`${item.product_id}_${index}`)}
            <button type="button" class="nr-small" onclick={() => onOpenDetail(item)}>
              <span class="nr-small-thumb">
                <img src={item.image_url ?? ""} alt={item.title} loading="lazy" />
                {#if gameAccess(item) !== "free"}
                  <span class="nr-type-badge">{t(accessLabel(gameAccess(item)))}</span>
                {/if}
                {#if item.price !== null && item.price > 0}
                  <span class="nr-price-tag">¥{item.price.toLocaleString(locale())}</span>
                {/if}
              </span>
              <span class="nr-small-title">{item.title}</span>
            </button>
          {/each}
        </div>
      </section>
    {/if}

    <!-- 新着アイテム -->
    {#if newItems.length > 0}
      <section class="newrelease-shelf">
        <div class="nr-head-row">
          <h2 class="nr-heading">{t("new_items")}</h2>
          <div class="nr-floor-tabs">
            <button
              type="button"
              class="nr-floor-tab"
              class:active={newItemsFloor === "free"}
              onclick={() => onLoadNewItems("free")}
            >
              {t("free")}
            </button>
            <button
              type="button"
              class="nr-floor-tab"
              class:active={newItemsFloor === "paid"}
              onclick={() => onLoadNewItems("paid")}
            >
              {t("paid")}
            </button>
          </div>
        </div>
        <div class="nr-strip">
          {#each newItems.slice(0, 6) as item, index (`${item.product_id}_${index}`)}
            <button type="button" class="nr-small" onclick={() => onOpenDetail(item)}>
              <span class="nr-small-thumb">
                <img src={item.image_url ?? ""} alt={item.title} loading="lazy" />
                {#if gameAccess(item) !== "free"}
                  <span class="nr-type-badge">{t(accessLabel(gameAccess(item)))}</span>
                {/if}
                {#if item.price !== null && item.price > 0}
                  <span class="nr-price-tag">¥{item.price.toLocaleString(locale())}</span>
                {/if}
              </span>
              <span class="nr-small-title">{item.title}</span>
            </button>
          {/each}
        </div>
      </section>
    {/if}

    <!-- 無料ランキング -->
    {#if freePopularRanking.length > 0}
      <section class="newrelease-shelf">
        <div class="nr-head-row">
          <h2 class="nr-heading">{t("popular_free_to_play_games")}</h2>
        </div>
        <div class="nr-strip">
          {#each freePopularRanking.slice(0, 8) as item, index (`${item.product_id}_${index}`)}
            <button type="button" class="nr-small" onclick={() => onOpenDetail(item)}>
              <span class="nr-small-thumb">
                <img src={item.image_url ?? ""} alt={item.title} loading="lazy" />
              </span>
              <span class="nr-small-title">{index + 1}. {item.title}</span>
            </button>
          {/each}
        </div>
      </section>
    {/if}

    {#if freeStartRanking.length > 0}
      <section class="newrelease-shelf">
        <div class="nr-head-row">
          <h2 class="nr-heading">{t("most_played_free_games")}</h2>
        </div>
        <div class="nr-strip">
          {#each freeStartRanking.slice(0, 8) as item, index (`${item.product_id}_${index}`)}
            <button type="button" class="nr-small" onclick={() => onOpenDetail(item)}>
              <span class="nr-small-thumb">
                <img src={item.image_url ?? ""} alt={item.title} loading="lazy" />
              </span>
              <span class="nr-small-title">{index + 1}. {item.title}</span>
            </button>
          {/each}
        </div>
      </section>
    {/if}

    <!-- 遊び放題 shelves -->
    {#if premiumRanking.length > 0}
      <section class="newrelease-shelf">
        <div class="nr-head-row">
          <h2 class="nr-heading">{t("subscription_popularity_ranking")}</h2>
          <button type="button" class="nr-see-all" onclick={onOpenPremiumCatalog}>
            {t("view_all")} <span aria-hidden="true">›</span>
          </button>
        </div>
        <div class="nr-strip">
          {#each premiumRanking.slice(0, 6) as item, index (`${item.product_id}_${index}`)}
            <button type="button" class="nr-small" onclick={() => onOpenDetail(item)}>
              <span class="nr-small-thumb">
                <img src={item.image_url ?? ""} alt={item.title} loading="lazy" />
              </span>
              <span class="nr-small-title">{index + 1}. {item.title}</span>
            </button>
          {/each}
        </div>
      </section>
    {/if}

    {#if premiumRecent.length > 0}
      <section class="newrelease-shelf">
        <div class="nr-head-row">
          <h2 class="nr-heading">{t("recently_added_subscription_games")}</h2>
          <button type="button" class="nr-see-all" onclick={onOpenPremiumCatalog}>
            {t("view_all")} <span aria-hidden="true">›</span>
          </button>
        </div>
        <div class="nr-strip">
          {#each premiumRecent.slice(0, 6) as item, index (`${item.product_id}_${index}`)}
            <button type="button" class="nr-small" onclick={() => onOpenDetail(item)}>
              <span class="nr-small-thumb">
                <img src={item.image_url ?? ""} alt={item.title} loading="lazy" />
              </span>
              <span class="nr-small-title">{item.title}</span>
            </button>
          {/each}
        </div>
      </section>
    {/if}
  </main>
</div>

<style>
  .store-top-layout {
    display: flex;
    height: 100%;
    overflow: hidden;
  }

  .store-left-sidebar {
    width: 230px;
    padding: 16px 12px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    overflow-y: auto;
    background-color: var(--dmm-surface-muted);
    border-right: 1px solid var(--dmm-gray-border);
  }

  .white-sidebar-card {
    background-color: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-card);
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    box-shadow: var(--dmm-shadow-card);
  }

  .card-head-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .card-head-title {
    font-size: 12px;
    font-weight: bold;
    color: var(--dmm-text-main);
  }

  .quick-games-grid {
    display: grid;
    grid-template-columns: repeat(2, 72px);
    justify-content: center;
    gap: 12px;
    margin: 8px 0 10px 0;
  }

  .quick-game-item {
    background: transparent;
    border: none;
    padding: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    cursor: pointer;
    text-align: center;
    width: 72px;
    transition: opacity 0.15s;
  }

  .quick-game-item:hover {
    opacity: 0.8;
  }

  .quick-game-thumb-box {
    width: 72px;
    height: 72px;
    border-radius: 4px;
    overflow: hidden;
    background-color: var(--dmm-surface-sunken);
    border: 1px solid var(--dmm-gray-border);
    box-shadow: var(--dmm-shadow-card);
  }

  .quick-game-icon-img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .quick-game-item-title {
    font-size: 10px;
    color: var(--dmm-text-main);
    margin-top: 4px;
    line-height: 1.3;
    height: 26px;
    display: -webkit-box;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    text-overflow: ellipsis;
    word-break: break-all;
    width: 100%;
  }

  .quick-mygames-nav-wrap {
    margin-top: 2px;
  }

  .quick-empty-text {
    font-size: 11px;
    color: var(--dmm-text-muted);
    text-align: center;
    padding: 10px 0;
  }

  .points-number-row {
    display: flex;
    align-items: baseline;
    gap: 4px;
  }

  .points-big {
    font-size: 20px;
    font-weight: 900;
  }

  .points-unit {
    font-size: 12px;
    color: var(--dmm-text-muted);
  }

  .points-refresh-wrap {
    margin-right: auto;
  }

  .rank-subtext {
    font-size: 10px;
    color: var(--dmm-text-muted);
  }

  .rank-gr-row {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: var(--dmm-text-muted);
  }

  .gr-num {
    font-weight: bold;
    color: var(--dmm-text-main);
  }

  .dmm-news-ul {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .dmm-news-ul > li {
    min-width: 0;
  }

  .news-list-card :global(.ui-button) {
    min-width: 0;
    white-space: normal;
    overflow-wrap: anywhere;
  }

  .store-showcase-viewport {
    flex: 1;
    overflow-y: auto;
    padding: 16px 24px;
    padding-bottom: calc(16px + var(--download-dock-h, 0px));
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .store-search-bar-wrap {
    display: flex;
    justify-content: flex-end;
    position: relative;
    width: 320px;
    margin-left: auto;
    padding: 0;
  }

  .store-keyword-input {
    width: 100%;
    box-sizing: border-box;
    height: var(--dmm-control-h);
    border: 1px solid var(--dmm-border-strong);
    border-radius: calc(var(--dmm-control-h) / 2);
    padding: 0 36px 0 14px;
    font-size: 12px;
    color: var(--dmm-text-main);
    outline: none;
    background-color: var(--dmm-surface);
  }

  .store-keyword-input:focus {
    border-color: var(--dmm-blue);
  }

  .store-search-icon-btn {
    position: absolute;
    right: 4px;
    top: 4px;
    width: 24px;
    height: 24px;
    border-radius: 50%;
    background-color: var(--dmm-blue);
    border: none;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
  }

  .store-hero-carousel-block {
    display: flex;
    flex-direction: column;
    width: 100%;
    max-width: 1371px;
    margin: 0 auto;
    isolation: isolate;
    gap: 8px;
  }

  .hero-stage {
    position: relative;
    width: 100%;
    overflow: visible;
  }

  .hero-stage-inner {
    position: relative;
    width: 100%;
    cursor: pointer;
  }

  .hero-left-panel {
    position: absolute;
    inset: 0 70% 0 0;
    z-index: 3;
    overflow: visible;
    display: flex;
    align-items: stretch;
    justify-content: flex-start;
    pointer-events: none;
  }

  .hero-sub-banner-img {
    display: block;
    height: 100%;
    width: auto;
    max-width: 960px;
    object-fit: cover;
    object-position: left center;
    overflow: visible;
  }

  .hero-right-panel {
    display: flex;
    justify-content: flex-end;
    margin-left: 30%;
    width: 70%;
  }

  .hero-media-box {
    position: relative;
    width: 100%;
    max-width: 960px;
    aspect-ratio: 16 / 9;
    overflow: hidden;
    border-radius: 4px;
    background-color: #111820;
  }

  .hero-video,
  .hero-image {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    opacity: 0;
    transition: opacity 0.35s ease;
  }

  .hero-media-box.ready .hero-video,
  .hero-media-box.ready .hero-image {
    opacity: 1;
  }

  .hero-media-loading {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background-image: linear-gradient(100deg, #111820 30%, #1c2733 50%, #111820 70%);
    background-size: 240% 100%;
    animation: hero-loading-shimmer 1.6s linear infinite;
    transition: opacity 0.3s ease;
    z-index: 2;
  }

  .hero-media-loading.is-hidden {
    opacity: 0;
    pointer-events: none;
  }

  .hero-loading-spinner {
    width: 28px;
    height: 28px;
    border-radius: 50%;
    border: 2px solid rgba(255, 255, 255, 0.22);
    border-top-color: rgba(255, 255, 255, 0.75);
    animation: hero-loading-spin 0.9s linear infinite;
  }

  @keyframes hero-loading-shimmer {
    from {
      background-position: 130% 0;
    }
    to {
      background-position: -130% 0;
    }
  }

  @keyframes hero-loading-spin {
    to {
      transform: rotate(360deg);
    }
  }

  .hero-audio {
    position: absolute;
    right: 10px;
    bottom: 10px;
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 4px;
    border-radius: 999px;
    background: rgba(0, 0, 0, 0.55);
    backdrop-filter: blur(2px);
    z-index: 4;
  }

  .hero-audio-btn {
    position: relative;
    width: 30px;
    height: 30px;
    flex: 0 0 auto;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: rgba(255, 255, 255, 0.92);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .hero-audio-btn:hover {
    background: rgba(255, 255, 255, 0.14);
  }

  .hero-audio-btn svg {
    position: absolute;
    inset: 0;
    margin: auto;
    transition: opacity 0.18s ease, transform 0.18s ease;
  }

  .hero-audio-btn svg + svg {
    opacity: 0;
    transform: scale(0.6);
  }

  .hero-audio-btn.muted svg:first-child {
    opacity: 0;
    transform: scale(0.6);
  }

  .hero-audio-btn.muted svg + svg {
    opacity: 1;
    transform: none;
  }

  .hero-audio-slider {
    width: 0;
    opacity: 0;
    height: 30px;
    margin: 0;
    padding: 0;
    border: 0;
    background: transparent !important;
    box-shadow: none;
    appearance: none;
    -webkit-appearance: none;
    cursor: pointer;
    transition: width 0.2s ease, opacity 0.2s ease, margin 0.2s ease;
  }

  .hero-audio-slider::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 999px;
    background: linear-gradient(
      to right,
      var(--dmm-orange) var(--range-progress, 0%),
      rgba(255, 255, 255, 0.4) var(--range-progress, 0%)
    );
  }

  .hero-audio-slider::-webkit-slider-thumb {
    width: 12px;
    height: 12px;
    margin-top: -4px;
    appearance: none;
    -webkit-appearance: none;
    border: 2px solid rgba(255, 255, 255, 0.92);
    border-radius: 50%;
    background: var(--dmm-orange);
    box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.7);
  }

  .hero-audio-slider::-moz-range-track {
    height: 4px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.4);
  }

  .hero-audio-slider::-moz-range-progress {
    height: 4px;
    border-radius: 999px;
    background: var(--dmm-orange);
  }

  .hero-audio-slider::-moz-range-thumb {
    width: 8px;
    height: 8px;
    border: 2px solid rgba(255, 255, 255, 0.92);
    border-radius: 50%;
    background: var(--dmm-orange);
    box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.7);
  }

  .hero-audio:hover .hero-audio-slider,
  .hero-audio:focus-within .hero-audio-slider {
    width: 78px;
    opacity: 1;
    margin: 0 6px 0 2px;
  }

  .hero-nav-arrow-btn {
    position: absolute;
    top: 50%;
    transform: translateY(-50%);
    width: 36px;
    height: 60px;
    background: rgba(0, 0, 0, 0.3);
    color: #ffffff;
    border: none;
    font-size: 28px;
    line-height: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    z-index: 5;
    opacity: 0;
    transition: opacity 0.2s, background 0.2s;
  }

  .hero-stage:hover .hero-nav-arrow-btn {
    opacity: 1;
  }

  .hero-nav-arrow-btn:hover {
    background: rgba(0, 0, 0, 0.6);
  }

  .hero-nav-arrow-btn.prev {
    left: -8px;
    border-radius: 4px;
  }

  .hero-nav-arrow-btn.next {
    right: -8px;
    border-radius: 4px;
  }

  .hero-strip-row {
    display: flex;
    gap: 8px;
    width: 100%;
  }

  .hero-strip-thumb {
    position: relative;
    flex: 1 1 0;
    min-width: 0;
    max-width: 25%;
    aspect-ratio: 340 / 90;
    height: auto;
    border-radius: 3px;
    overflow: hidden;
    border: none;
    padding: 0;
    cursor: pointer;
    background-color: var(--dmm-surface-sunken);
    opacity: 0.4;
    transition: opacity 0.2s;
  }

  .hero-strip-thumb:hover {
    opacity: 0.8;
  }

  .hero-strip-thumb.active {
    opacity: 1;
  }

  .hero-strip-thumb.active::before {
    content: "";
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 2px;
    background-color: var(--dmm-orange);
    z-index: 3;
  }

  .hero-strip-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    border-radius: 2px;
    display: block;
  }

  .store-event-banners-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 12px;
    margin-top: 4px;
  }

  .event-banner-card {
    background-color: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-card);
    overflow: hidden;
    padding: 0;
    cursor: pointer;
    aspect-ratio: 16 / 9;
    box-shadow: var(--dmm-shadow-card);
    transition: transform 0.15s, box-shadow 0.15s;
  }

  .event-banner-card:hover {
    transform: translateY(-2px);
    box-shadow: var(--dmm-shadow-card-hover);
  }

  .event-banner-card img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .prerelease-section {
    padding: 4px 0 18px;
  }
  .prerelease-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 16px 18px;
  }
  .prerelease-card-shell {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
    min-width: 0;
  }
  .prerelease-card {
    display: flex;
    flex-direction: column;
    gap: 4px;
    background: transparent;
    border: none;
    padding: 0;
    text-align: left;
    cursor: pointer;
    min-width: 0;
  }
  .prerelease-thumb {
    position: relative;
    display: block;
    width: 100%;
    aspect-ratio: 16 / 7;
    overflow: hidden;
    border-radius: 4px;
    background: var(--dmm-surface-sunken);
  }
  .prerelease-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .prerelease-card:hover .prerelease-title {
    color: var(--dmm-orange-ink);
  }
  .prerelease-tag {
    position: absolute;
    top: 6px;
    right: 6px;
    background: var(--dmm-danger-action);
    color: var(--dmm-danger-action-text);
    font-size: 10px;
    font-weight: 700;
    padding: 1px 6px;
    border-radius: 2px;
  }
  .prerelease-date {
    font-size: 11px;
    color: var(--dmm-text-muted);
  }
  .prerelease-title {
    font-size: 12px;
    color: var(--dmm-text-main);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .preregistered-status {
    align-self: flex-start;
    padding: 5px 9px;
    border-radius: 4px;
    background: var(--dmm-surface-sunken);
    color: var(--dmm-text-muted);
    font-size: 11px;
    font-weight: 600;
  }

  .newrelease-shelf {
    margin-top: 28px;
  }
  .nr-head-row {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .nr-heading {
    margin: 0;
    font-size: 18px;
    font-weight: 700;
    color: var(--dmm-text-main);
  }
  .nr-see-all {
    border: none;
    background: none;
    padding: 0;
    color: var(--dmm-orange-ink);
    font-size: 12px;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    gap: 3px;
  }
  .nr-slider {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .nr-slider-track {
    width: 130px;
    height: 3px;
    border-radius: 2px;
    background: var(--dmm-surface-sunken);
    overflow: hidden;
  }
  .nr-slider-fill {
    height: 100%;
    border-radius: 2px;
    background: var(--dmm-text-muted);
    transition: width 0.2s ease;
  }
  .nr-arrow {
    width: 26px;
    height: 26px;
    border: none;
    border-radius: 50%;
    background: var(--dmm-surface-sunken);
    color: var(--dmm-text-main);
    font-size: 15px;
    line-height: 1;
    cursor: pointer;
  }
  .nr-arrow:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .nr-arrow:not(:disabled):hover {
    background: var(--dmm-surface-sunken);
  }
  .nr-featured-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
    margin-top: 12px;
  }
  .nr-featured {
    display: flex;
    gap: 14px;
    padding: 12px;
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: 6px;
  }
  .nr-cover-btn {
    position: relative;
    flex: 0 0 138px;
    height: 138px;
    padding: 0;
    border: none;
    border-radius: 3px;
    background: var(--dmm-surface-sunken);
    overflow: hidden;
    cursor: pointer;
  }
  .nr-cover-btn img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nr-date {
    position: absolute;
    top: 0;
    left: 0;
    display: flex;
    gap: 3px;
    align-items: baseline;
    padding: 2px 6px;
    background: var(--dmm-surface);
    color: var(--dmm-danger);
    font-size: 11px;
    font-weight: 700;
    border-bottom-right-radius: 4px;
  }
  .nr-date em {
    font-style: normal;
    font-size: 10px;
    font-weight: 500;
  }
  .nr-body {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .nr-title {
    border: none;
    background: none;
    padding: 0;
    text-align: left;
    font-size: 15px;
    font-weight: 700;
    line-height: 1.35;
    color: var(--dmm-text-main);
    cursor: pointer;
  }
  .nr-title:hover {
    color: var(--dmm-orange-ink);
  }
  .nr-intro {
    margin: 6px 0 0;
    font-size: 12px;
    line-height: 1.5;
    color: var(--dmm-text-muted);
    display: -webkit-box;
    line-clamp: 3;
    -webkit-line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .nr-maker {
    margin: 4px 0 0;
    font-size: 11px;
    color: var(--dmm-text-muted);
  }
  .nr-more-wrap {
    margin-top: auto;
    align-self: flex-end;
  }
  .nr-strip {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 12px;
    margin-top: 14px;
  }
  .nr-small {
    position: relative;
    padding: 0;
    border: none;
    background: none;
    text-align: left;
    cursor: pointer;
  }
  .nr-small-thumb {
    position: relative;
    display: block;
    aspect-ratio: 1 / 1;
    border-radius: 3px;
    background: var(--dmm-surface-sunken);
    overflow: hidden;
  }
  .nr-small-thumb img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nr-date-small {
    top: 4px;
    left: 4px;
    border-radius: 3px;
  }
  .nr-small-title {
    display: -webkit-box;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    margin-top: 6px;
    font-size: 11px;
    line-height: 1.4;
    color: var(--dmm-text-main);
  }

  .stale-banner {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 8px 12px 0;
    padding: 6px 10px;
    border: 1px solid var(--dmm-warn-border);
    background: var(--dmm-warn-bg);
    color: var(--dmm-warn-text);
    font-size: 11px;
    border-radius: 4px;
  }
  .stale-retry {
    margin-left: auto;
    border: 1px solid var(--dmm-warn-border);
    background: var(--dmm-surface);
    color: var(--dmm-warn-text);
    font-size: 11px;
    padding: 2px 8px;
    border-radius: 3px;
    cursor: pointer;
  }
  .nr-floor-tabs {
    margin-left: auto;
    display: flex;
    gap: 6px;
  }
  .nr-floor-tab {
    display: inline-flex;
    align-items: center;
    min-height: 24px;
    border: 1px solid var(--dmm-border-strong);
    background: var(--dmm-surface);
    color: var(--dmm-text-muted);
    font-size: 11px;
    padding: 3px 12px;
    border-radius: 12px;
    cursor: pointer;
  }
  .nr-floor-tab.active {
    border-color: var(--dmm-orange);
    color: var(--dmm-orange-ink);
    font-weight: 700;
  }
  .nr-type-badge {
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
  .nr-price-tag {
    position: absolute;
    right: 4px;
    bottom: 4px;
    background: rgba(0, 0, 0, 0.68);
    color: #fff;
    font-size: 10px;
    padding: 1px 5px;
    border-radius: 3px;
  }
  .nr-small:hover .nr-small-title {
    color: var(--dmm-orange-ink);
  }

  .recent-checked-list {
    list-style: none;
    margin: 8px 0 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .recent-checked-row {
    display: flex;
    gap: 8px;
    align-items: center;
    width: 100%;
    padding: 0;
    border: none;
    background: none;
    text-align: left;
    cursor: pointer;
  }
  .recent-checked-row img {
    flex: 0 0 auto;
    width: 38px;
    height: 38px;
    border-radius: 3px;
    object-fit: cover;
    background: var(--dmm-surface-sunken);
  }
  .recent-checked-meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .recent-checked-title {
    font-size: 11px;
    line-height: 1.35;
    color: var(--dmm-text-main);
    display: -webkit-box;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .recent-checked-row:hover .recent-checked-title {
    color: var(--dmm-orange-ink);
  }
</style>
