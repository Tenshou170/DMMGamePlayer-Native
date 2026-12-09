<script lang="ts">
  import { playedLabel, rankGaugePercent } from "#lib/gameMeta.js";
  import { locale, t } from "#lib/i18n.svelte";
  import {
    countBrowserGames,
    filterBrowserGames,
    type LibraryFloor,
    type LibraryFormat,
    type LibraryInstallState,
    type LibrarySort,
  } from "#lib/library.js";
  import type {
    BrowserGame,
    GameCustomConfig,
    GameItem,
    UpdateInfo,
    GenericBanner,
    HomeGameItem,
    MissionHeadline,
    UserRankInfo,
  } from "#lib/types.js";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import ThemedSelect from "./ThemedSelect.svelte";

  function playExpiryLabel(game: GameItem): string | null {
    if (!game.is_expiration_for_play || !game.expiration_at) return null;
    const ms = Date.parse(game.expiration_at);
    if (!Number.isFinite(ms)) return null;
    const diffSec = Math.floor((ms - Date.now()) / 1000);
    if (diffSec <= 0) return t("play_expiry", { remaining: t("expired") });
    const days = Math.floor(diffSec / 86400);
    const hours = Math.floor((diffSec % 86400) / 3600);
    const mins = Math.max(1, Math.floor((diffSec % 3600) / 60));
    const remaining =
      days > 0 ? `${days}d ${hours}h` : hours > 0 ? `${hours}h ${mins}m` : `${mins}m`;
    return t("play_expiry", { remaining });
  }

  let {
    libraryFloor = $bindable(),
    libraryFormat = $bindable(),
    libraryInstallState = $bindable(),
    librarySort = $bindable(),
    filterUpdateOnly = $bindable(),
    filterFavoriteOnly = $bindable(),
    searchQuery = $bindable(),
    libraryCounts,
    filteredGames,
    browserGames,
    installedSet,
    updateSet,
    updateInfos,
    bulkUpdateRunning,
    bulkUpdateDone,
    bulkUpdateTotal,
    gameConfigMap,
    userRank,
    genericBanners,
    missionHeadline,
    myGameRecommendationItems,
    onOpenActivationModal,
    onSelectTab,
    onOpenExternalUrl,
    onUpdateAllGames,
    onLaunchBrowserGame,
    onToggleBrowserGamePin,
    onTriggerLaunch,
    onOpenDownloadModal,
    onOpenContextMenu,
    onOpenDetail,
    formatPlaytime,
  }: {
    libraryFloor: LibraryFloor;
    libraryFormat: LibraryFormat;
    libraryInstallState: LibraryInstallState;
    librarySort: LibrarySort;
    filterUpdateOnly: boolean;
    filterFavoriteOnly: boolean;
    searchQuery: string;
    libraryCounts: { all: number; general: number; adult: number };
    filteredGames: GameItem[];
    browserGames: BrowserGame[];
    installedSet: Set<string>;
    updateSet: Set<string>;
    updateInfos: UpdateInfo[];
    bulkUpdateRunning: boolean;
    bulkUpdateDone: number;
    bulkUpdateTotal: number;
    gameConfigMap: Record<string, GameCustomConfig>;
    userRank: UserRankInfo | null;
    genericBanners: GenericBanner[];
    missionHeadline: MissionHeadline | null;
    myGameRecommendationItems: HomeGameItem[];
    onOpenActivationModal: () => void;
    onSelectTab: (tab: "mypage" | "mission") => void;
    onOpenExternalUrl: (url: string | null) => void;
    onUpdateAllGames: () => void;
    onLaunchBrowserGame: (bg: BrowserGame) => void;
    onToggleBrowserGamePin: (bg: BrowserGame) => void;
    onTriggerLaunch: (game: GameItem) => void;
    onOpenDownloadModal: (game: GameItem) => void;
    onOpenContextMenu: (game: GameItem, x: number, y: number) => void;
    onOpenDetail: (item: HomeGameItem) => void;
    formatPlaytime: (seconds: number) => string;
  } = $props();

  let filteredBrowserGames = $derived(
    filterBrowserGames({
      games: browserGames,
      floor: libraryFloor,
      search: searchQuery,
      favoriteOnly: filterFavoriteOnly,
      sort: librarySort,
      locale: locale(),
      gameConfigs: gameConfigMap,
    }),
  );
  let visibleLibraryCounts = $derived(
    libraryFormat === "browser" ? countBrowserGames(browserGames) : libraryCounts,
  );
  let visibleGamesCount = $derived(
    libraryFormat === "browser" ? filteredBrowserGames.length : filteredGames.length,
  );
</script>

<div class="mygames-layout">
  <!-- Left Filter Sidebar (Width: 210px) -->
  <aside class="mygames-sidebar">
    <div class="sidebar-top-heading">{t("my_games")}</div>

    <!-- Floor segregation: independent of the store toggle, so owned general and R18
         titles are both reachable without switching stores. -->
    <div class="floor-filter-row">
      <div class="floor-filter-btn-wrap">
        <Button
          variant="flat"
          size="sm"
          fullWidth
          aria-pressed={libraryFloor === "all"}
          onclick={() => (libraryFloor = "all")}
        >
          {t("all")}
          <span class="floor-filter-count">{visibleLibraryCounts.all}</span>
        </Button>
      </div>
      <div class="floor-filter-btn-wrap">
        <Button
          variant="flat"
          size="sm"
          fullWidth
          aria-pressed={libraryFloor === "general"}
          onclick={() => (libraryFloor = "general")}
        >
          {t("general")}
          <span class="floor-filter-count">{visibleLibraryCounts.general}</span>
        </Button>
      </div>
      <div class="floor-filter-btn-wrap">
        <Button
          variant="flat"
          size="sm"
          fullWidth
          aria-pressed={libraryFloor === "adult"}
          onclick={() => (libraryFloor = "adult")}
        >
          R18
          <span class="floor-filter-count">{visibleLibraryCounts.adult}</span>
        </Button>
      </div>
    </div>

    <!-- Filter Section Heading & Reset -->
    <div class="filter-header-line">
      <span class="filter-lbl">{t("filters")}</span>
      <Button
        variant="link"
        size="sm"
        onclick={() => {
          libraryFloor = "all";
          libraryFormat = "downloads";
          libraryInstallState = "all";
          filterUpdateOnly = false;
          filterFavoriteOnly = false;
          searchQuery = "";
        }}
      >
        {t("reset")}
      </Button>
    </div>

    <!-- Format: downloads or browser games, mutually exclusive -->
    <div class="format-buttons-row">
      <Button
        variant="flat"
        fullWidth
        align="start"
        aria-pressed={libraryFormat === "downloads"}
        onclick={() => (libraryFormat = "downloads")}
      >
        {t("downloads")}
      </Button>
      <Button
        variant="flat"
        fullWidth
        align="start"
        aria-pressed={libraryFormat === "browser"}
        onclick={() => (libraryFormat = "browser")}
      >
        {t("browser")}
      </Button>
    </div>

    <!-- Install state: all / installed / owned but not installed -->
    {#if libraryFormat === "downloads"}
      <div class="sidebar-dropdown-group">
        <ThemedSelect
          class="dmm-select"
          options={[
            { value: "all", label: t("all") },
            { value: "installed", label: t("installed") },
            { value: "uninstalled", label: t("not_installed") },
          ]}
          bind:value={libraryInstallState}
          ariaLabel={t("status")}
        />
      </div>
    {/if}

    <!-- Checkboxes -->
    <div class="sidebar-checkboxes-list">
      {#if libraryFormat === "downloads"}
        <label class="dmm-checkbox-lbl">
          <input type="checkbox" bind:checked={filterUpdateOnly} />
          <span>{t("update_available")}</span>
        </label>
      {/if}
      <label class="dmm-checkbox-lbl">
        <input type="checkbox" bind:checked={filterFavoriteOnly} />
        <span>{t("favorites_only")}</span>
      </label>
    </div>

    <!-- Activation Code Button -->
    <Button variant="secondary" size="sm" fullWidth onclick={onOpenActivationModal}>
      {t("redeem_activation_code")}
    </Button>

    <!-- GAMES Rank Widget inside Sidebar -->
    <div class="sidebar-rank-box">
      <div class="rank-name-row">
        <span class="rank-lbl">{t("games_rank")}</span>
        <button
          type="button"
          class="ext-btn"
          title={t("games_my_page")}
          onclick={() => onSelectTab("mypage")}
        >
          ↗
        </button>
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

  <!-- Main Library Viewport -->
  <main class="mygames-main-viewport">
    <!-- Top Mission Announcement Bar -->
    <div class="weekly-mission-banner">
      <div class="mission-text-line">
        <span class="orange-dot">●</span>
        <span>
          {#if missionHeadline}
            【{missionHeadline.category === "weekly"
              ? t("weekly_missions")
              : missionHeadline.category === "monthly"
                ? t("monthly_missions")
                : t("missions")}】{missionHeadline.title}
            {#if missionHeadline.objective}
              {t("mission_progress", {
                done: missionHeadline.objective.achieved,
                total: missionHeadline.objective.requested,
              })}
            {/if}
          {:else}
            {t("couldn_t_load_mission_information")}
          {/if}
        </span>
      </div>
      <Button variant="link" size="sm" onclick={() => onSelectTab("mission")}>
        {t("view_missions")} &gt;
      </Button>
    </div>

    <!-- Sorting & Count Controls Bar -->
    <div class="mygames-controls-bar">
      <div class="controls-left">
        <ThemedSelect
          class="sort-select"
          options={[
            { value: "recent", label: t("recently_played") },
            { value: "playtime", label: t("sort_playtime") },
            { value: "title", label: t("title") },
          ]}
          bind:value={librarySort}
          ariaLabel={t("sort_options")}
        />
        <span class="games-count-label">
          {visibleGamesCount}{t(visibleGamesCount === 1 ? "one_title" : "titles_2")}
        </span>
      </div>

      <div class="controls-right">
        {#if updateInfos.length > 0}
          <Button
            variant="primary"
            size="sm"
            disabled={bulkUpdateRunning}
            title={t("apply_every_pending_update")}
            onclick={onUpdateAllGames}
          >
            <Icon name="refresh" size={14} />
            {bulkUpdateRunning
              ? t("updating", {
                  done: bulkUpdateDone,
                  total: bulkUpdateTotal,
                })
              : t("update_all", { count: updateInfos.length })}
          </Button>
        {/if}
        <form
          class="title-search-wrap"
          onsubmit={(e) => {
            e.preventDefault();
          }}
        >
          <input
            type="search"
            placeholder={t("search_by_title")}
            bind:value={searchQuery}
          />
          <div class="title-search-submit">
            <Button type="submit" variant="icon" size="sm" aria-label={t("search")}>
              <Icon name="search" />
            </Button>
          </div>
        </form>
      </div>
    </div>

    <!-- Browser library: its own view so browser titles never mix with downloads -->
    {#if libraryFormat === "browser"}
      {#if filteredBrowserGames.length === 0}
        <div class="empty-library-msg">
          <p>{t("no_browser_games")}</p>
        </div>
      {:else}
        <div class="mygames-cards-grid">
          {#each filteredBrowserGames as bg (bg.product_id)}
            <div class="dmm-game-card browser-card">
              <div
                class="card-cover-box"
                role="button"
                tabindex="0"
                onclick={() => onLaunchBrowserGame(bg)}
                onkeydown={(e) => {
                  if (e.key === "Enter") onLaunchBrowserGame(bg);
                }}
              >
                <img
                  src={bg.image_url || "/dmm-assets/images/games_logo.png"}
                  alt={bg.title}
                  loading="lazy"
                />
                {#if bg.is_adult}
                  <span class="card-badge-chip card-badge-chip--adult">R18</span>
                {/if}
                <div class="card-cover-hover-overlay">
                  <Button
                    variant="primary"
                    size="sm"
                    fullWidth
                    onclick={(e) => {
                      e.stopPropagation();
                      onLaunchBrowserGame(bg);
                    }}
                  >
                    {t("play_2")}
                  </Button>
                </div>
              </div>
              <div class="card-content-box">
                <div class="title-and-menu">
                  <span class="game-card-title" title={bg.title}>{bg.title}</span>
                  <button
                    type="button"
                    class="card-dots-btn browser-pin-btn"
                    title={t(
                      bg.game_type
                        ? bg.is_favorite
                          ? "unpin_from_top"
                          : "pin_to_top"
                        : "browser_game_type_unavailable",
                    )}
                    aria-label={t(
                      bg.game_type
                        ? bg.is_favorite
                          ? "unpin_from_top"
                          : "pin_to_top"
                        : "browser_game_type_unavailable",
                    )}
                    aria-pressed={bg.is_favorite}
                    disabled={!bg.game_type}
                    onclick={(event) => {
                      event.stopPropagation();
                      onToggleBrowserGamePin(bg);
                    }}
                  >
                    <Icon name="pin" size={14} />
                  </button>
                </div>
                <div class="card-subtitle-line">
                  {playedLabel(bg, locale()) || t("browser_games")}
                  {#if (gameConfigMap[bg.product_id]?.playtime_seconds ?? 0) >= 60}
                    <span class="card-playtime">
                      · {t("play_time", {
                        time: formatPlaytime(gameConfigMap[bg.product_id]?.playtime_seconds ?? 0),
                      })}
                    </span>
                  {/if}
                </div>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    {:else if filteredGames.length === 0}
      <div class="empty-library-msg">
        <p>{t("no_matching_games_found")}</p>
      </div>
    {:else}
      <div class="mygames-cards-grid">
        {#each filteredGames as game}
          <div class="dmm-game-card" data-ctx="game" data-pid={game.product_id}>
            <!-- Cover Thumbnail with Hover Overlay -->
            <div
              class="card-cover-box"
              role="button"
              tabindex="0"
              onclick={() => {
                if (installedSet.has(game.product_id)) {
                  onTriggerLaunch(game);
                } else {
                  onOpenDownloadModal(game);
                }
              }}
              onkeydown={(e) => {
                if (e.key === "Enter") {
                  if (installedSet.has(game.product_id)) onTriggerLaunch(game);
                  else onOpenDownloadModal(game);
                }
              }}
            >
              <img
                src={game.package_image_url || "/dmm-assets/images/games_logo.png"}
                alt={game.title}
                loading="lazy"
                decoding="async"
              />
              {#if game.is_adult}
                <span class="card-badge-chip card-badge-chip--adult">R18</span>
              {/if}
              {#if updateSet.has(game.product_id)}
                <span
                  class="card-badge-chip card-badge-chip--update"
                  title={t("a_new_version_is_available")}
                >
                  {t("update")}
                </span>
              {/if}

              <div class="card-cover-hover-overlay">
                <Button
                  variant="primary"
                  size="sm"
                  fullWidth
                  onclick={(e) => {
                    e.stopPropagation();
                    if (installedSet.has(game.product_id)) {
                      onTriggerLaunch(game);
                    } else {
                      onOpenDownloadModal(game);
                    }
                  }}
                >
                  {t("play_download_version")}
                </Button>
              </div>
            </div>

            <!-- Details & Actions -->
            <div class="card-content-box">
              <div class="title-and-menu">
                <span class="game-card-title" title={game.title}>{game.title}</span>
                <button
                  type="button"
                  class="card-dots-btn"
                  onclick={(e) => {
                    e.stopPropagation();
                    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
                    onOpenContextMenu(game, rect.left, rect.bottom + 4);
                  }}
                  title={t("menu")}
                >
                  ⋮
                </button>
              </div>

              <!-- Subtitle / Last Played -->
              <div class="card-subtitle-line">
                {#if game.is_new_release}
                  <span class="new-flag">{t("new_2")}</span>
                {/if}
                {#if game.is_pre_registered}
                  <span class="prereg-label">{t("pre_registered")}</span>
                {:else}
                  {playedLabel(game, locale()) || t("not_played")}
                {/if}
                {#if (game.total_play_time ?? 0) + (gameConfigMap[game.product_id]?.playtime_seconds ?? 0) >= 60}
                  <span class="card-playtime">
                    · {t("play_time", {
                      time: formatPlaytime(
                        (game.total_play_time ?? 0) +
                          (gameConfigMap[game.product_id]?.playtime_seconds ?? 0)
                      ),
                    })}
                  </span>
                {/if}
              </div>
              {#if playExpiryLabel(game)}
                <div class="card-subtitle-line card-expiry-line">{playExpiryLabel(game)}</div>
              {/if}
            </div>
          </div>
        {/each}
      </div>
    {/if}

    <!-- Recommended Games Shelf Below (あなたにおすすめのゲーム) -->
    {#if myGameRecommendationItems.length > 0}
      <div class="recommended-shelf-section">
        <div class="recommended-heading">{t("recommended_for_you")}</div>
        <div class="recommended-strip-row">
          {#each myGameRecommendationItems as rec (rec.product_id)}
            <button type="button" class="rec-game-card" onclick={() => onOpenDetail(rec)}>
              <div class="rec-thumb-wrap">
                <img src={rec.image_url || ""} alt={rec.title} loading="lazy" />
              </div>
              <div class="rec-meta">
                <div class="rec-title">{rec.title}</div>
                <div class="rec-genre">{rec.tags[0] || "RPG"}</div>
              </div>
            </button>
          {/each}
        </div>
      </div>
    {/if}
  </main>
</div>

<style>
  .mygames-layout {
    display: flex;
    height: 100%;
    overflow: hidden;
  }

  .mygames-sidebar {
    width: 220px;
    padding: 14px 12px;
    background-color: var(--dmm-surface);
    border-right: 1px solid var(--dmm-gray-border);
    display: flex;
    flex-direction: column;
    gap: 12px;
    overflow-y: auto;
    flex-shrink: 0;
  }

  .sidebar-top-heading {
    font-size: 16px;
    font-weight: bold;
    color: var(--dmm-text-main);
  }

  .floor-filter-row {
    display: flex;
    gap: 6px;
  }

  .floor-filter-btn-wrap {
    flex: 1;
    min-width: 0;
  }

  .floor-filter-count {
    font-size: 10px;
    color: var(--dmm-text-muted);
  }

  .floor-filter-btn-wrap :global([aria-pressed="true"] .floor-filter-count) {
    color: inherit;
    opacity: 0.85;
  }

  .filter-header-line {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 12px;
  }

  .filter-lbl {
    font-weight: bold;
    color: var(--dmm-text-muted);
  }

  .format-buttons-row {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .sidebar-checkboxes-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .dmm-checkbox-lbl {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--dmm-text-main);
    cursor: pointer;
  }

  .sidebar-rank-box {
    background-color: var(--dmm-surface-muted);
    border: 1px solid var(--dmm-gray-border);
    border-radius: 6px;
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .rank-live-row {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    font-weight: 600;
    color: var(--dmm-text-main);
  }

  .rank-badge-img {
    width: 16px;
    height: 16px;
    object-fit: contain;
    flex-shrink: 0;
  }

  .rank-name-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .rank-lbl {
    font-size: 11px;
    font-weight: bold;
  }

  .ext-btn {
    border: none;
    background: none;
    color: var(--dmm-text-muted);
    cursor: pointer;
    padding: 0 2px;
    font-size: 12px;
  }

  .ext-btn:hover {
    color: var(--dmm-text-main);
  }

  .rank-subtext {
    font-size: 11px;
    color: var(--dmm-text-muted);
  }

  .rank-gr-row {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: var(--dmm-text-muted);
  }

  .gr-num {
    font-weight: 700;
    color: var(--dmm-text-main);
  }

  .mygames-main-viewport {
    flex: 1;
    overflow-y: auto;
    padding: 16px 24px;
    padding-bottom: calc(16px + var(--download-dock-h, 0px));
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .weekly-mission-banner {
    background-color: var(--dmm-warn-bg);
    border: 1px solid var(--dmm-warn-border);
    color: var(--dmm-warn-text);
    border-radius: 4px;
    padding: 10px 14px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 12px;
  }

  .mission-text-line {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--dmm-warn-text);
  }

  .orange-dot {
    color: var(--dmm-orange-ink);
    font-size: 14px;
  }

  .mygames-controls-bar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding-bottom: 8px;
    border-bottom: 1px solid var(--dmm-gray-border);
  }

  .controls-left {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .games-count-label {
    font-size: 13px;
    color: var(--dmm-text-muted);
  }

  .controls-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .card-playtime {
    color: var(--dmm-text-muted);
  }

  .title-search-wrap {
    display: flex;
    position: relative;
    width: 220px;
  }

  .title-search-wrap input {
    width: 100%;
    box-sizing: border-box;
    height: var(--dmm-control-h);
    border: 1px solid var(--dmm-border-strong);
    border-radius: calc(var(--dmm-control-h) / 2);
    padding: 0 32px 0 12px;
    font-size: 12px;
    outline: none;
  }

  .title-search-submit {
    position: absolute;
    right: 2px;
    top: 2px;
  }

  .mygames-cards-grid {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 16px;
    align-items: start;
  }

  .dmm-game-card {
    width: 100%;
    background-color: transparent;
    border: none;
    border-radius: 6px;
    overflow: hidden;
    position: relative;
    box-shadow: none;
    display: flex;
    flex-direction: column;
    transition: transform 0.15s;
  }

  .browser-card {
    border: none;
    background: none;
    padding: 0;
    text-align: left;
    font: inherit;
    cursor: pointer;
  }

  .card-cover-box {
    position: relative;
    display: block;
    width: 100%;
    aspect-ratio: 1 / 1;
    border-radius: 6px;
    background-color: var(--dmm-surface-sunken);
    overflow: hidden;
    cursor: pointer;
  }

  .card-cover-box img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .card-cover-hover-overlay {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 6px;
    background: rgba(0, 0, 0, 0.42);
    opacity: 0;
    transition: opacity 0.12s;
  }

  .card-cover-box:hover .card-cover-hover-overlay,
  .card-cover-box:focus-within .card-cover-hover-overlay {
    opacity: 1;
  }

  .card-badge-chip {
    position: absolute;
    top: 4px;
    left: 4px;
    padding: 1px 4px;
    border-radius: 2px;
    background: rgba(0, 0, 0, 0.62);
    color: #ffffff;
    font-size: 9px;
    line-height: 1.4;
  }

  .card-badge-chip--update,
  .card-badge-chip--adult {
    display: inline-flex;
    align-items: center;
    min-height: 22px;
    padding: 3px 7px;
    border-radius: 3px;
    font-size: 12px;
    font-weight: 600;
    line-height: 1.2;
    white-space: nowrap;
  }

  .card-badge-chip--update {
    left: auto;
    right: 6px;
    background: var(--dmm-action-bg);
    color: var(--dmm-action-text);
  }

  .card-badge-chip--adult {
    left: 6px;
    right: auto;
    z-index: 2;
    background: var(--dmm-red);
    color: var(--dmm-text-inverse);
  }

  .card-content-box {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 6px 7px 7px;
    min-width: 0;
  }

  .title-and-menu {
    display: flex;
    align-items: flex-start;
    gap: 2px;
  }

  .game-card-title {
    flex: 1;
    min-width: 0;
    font-size: 11px;
    line-height: 1.35;
    color: var(--dmm-text-main);
    display: -webkit-box;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    word-break: break-word;
  }

  .card-dots-btn {
    flex: 0 0 auto;
    padding: 0 2px;
    border: none;
    background: none;
    color: var(--dmm-text-muted);
    font-size: 13px;
    line-height: 1;
    cursor: pointer;
  }

  .card-dots-btn:hover {
    color: var(--dmm-text-main);
  }

  .browser-pin-btn[aria-pressed="true"] {
    color: var(--dmm-action-bg);
  }

  .browser-pin-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .empty-library-msg {
    padding: 48px 16px;
    text-align: center;
    font-size: 12px;
    color: var(--dmm-text-muted);
  }

  .card-subtitle-line {
    font-size: 10px;
    color: var(--dmm-text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .new-flag {
    display: inline-block;
    margin-right: 5px;
    padding: 0 4px;
    border-radius: 3px;
    background: var(--dmm-red);
    color: #fff;
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.06em;
    line-height: 1.6;
    vertical-align: 1px;
  }

  .prereg-label {
    font-weight: 600;
    color: var(--dmm-danger);
  }

  .recommended-shelf-section {
    margin-top: 20px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .recommended-heading {
    font-size: 16px;
    font-weight: bold;
    color: var(--dmm-text-main);
  }

  .recommended-strip-row {
    display: grid;
    grid-template-columns: repeat(8, minmax(0, 1fr));
    gap: 14px;
    align-items: start;
  }

  .rec-game-card {
    width: 100%;
    background-color: transparent;
    border: none;
    border-radius: 6px;
    overflow: hidden;
    padding: 0;
    cursor: pointer;
    text-align: left;
    display: flex;
    flex-direction: column;
  }

  .rec-thumb-wrap {
    width: 100%;
    aspect-ratio: 1 / 1;
    border-radius: 6px;
    overflow: hidden;
    background-color: var(--dmm-surface-sunken);
  }

  .rec-thumb-wrap img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .rec-meta {
    padding: 6px 8px;
  }

  .rec-title {
    font-size: 11px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .rec-genre {
    font-size: 10px;
    color: var(--dmm-text-muted);
    margin-top: 2px;
  }
</style>
