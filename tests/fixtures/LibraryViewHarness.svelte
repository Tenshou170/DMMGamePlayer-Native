<script lang="ts">
  import LibraryView from "../../src/lib/components/LibraryView.svelte";
  import { setLocale } from "../../src/lib/i18n.svelte";
  import type {
    BrowserGame,
    GameCustomConfig,
  } from "../../src/lib/types.js";
  import type {
    LibraryFloor,
    LibraryFormat,
    LibraryInstallState,
    LibrarySort,
  } from "../../src/lib/library.js";

  setLocale("en");
  let libraryFloor = $state<LibraryFloor>("all");
  let libraryFormat = $state<LibraryFormat>("browser");
  let libraryInstallState = $state<LibraryInstallState>("all");
  let librarySort = $state<LibrarySort>("recent");
  let filterUpdateOnly = $state(false);
  let filterFavoriteOnly = $state(false);
  let searchQuery = $state("");
  let browserGames = $state<BrowserGame[]>([
    {
      product_id: "adult-browser",
      title: "Zeta adult browser",
      image_url: null,
      game_type: null,
      is_adult: true,
      last_played: "2024-01-01T00:00:00Z",
      last_played_text: null,
      is_favorite: true,
    },
    {
      product_id: "general-browser",
      title: "Alpha general browser",
      image_url: null,
      game_type: "GCL",
      is_adult: false,
      last_played: "2025-01-01T00:00:00Z",
      last_played_text: null,
      is_favorite: false,
    },
    {
      product_id: "favorite-general-browser",
      title: "Beta favorite general",
      image_url: null,
      game_type: "GCL",
      is_adult: false,
      last_played: "2023-01-01T00:00:00Z",
      last_played_text: null,
      is_favorite: true,
    },
  ]);
  function toggleBrowserGamePin(game: BrowserGame) {
    browserGames = browserGames.map((entry) =>
      entry.product_id === game.product_id
        ? { ...entry, is_favorite: !entry.is_favorite }
        : entry,
    );
  }
  const gameConfig = (product_id: string, playtime_seconds: number): GameCustomConfig => ({
    product_id,
    install_path: null,
    runner_path: null,
    wine_prefix: null,
    custom_wrapper: null,
    extra_env: {},
    discrete_gpu: false,
    playtime_seconds,
  });
  const gameConfigs: Record<string, GameCustomConfig> = {
    "adult-browser": gameConfig("adult-browser", 120),
    "general-browser": gameConfig("general-browser", 0),
    "favorite-general-browser": gameConfig("favorite-general-browser", 600),
  };
</script>

<LibraryView
  bind:libraryFloor
  bind:libraryFormat
  bind:libraryInstallState
  bind:librarySort
  bind:filterUpdateOnly
  bind:filterFavoriteOnly
  bind:searchQuery
  libraryCounts={{ all: 0, general: 0, adult: 0 }}
  filteredGames={[]}
  {browserGames}
  installedSet={new Set()}
  updateSet={new Set()}
  updateInfos={[]}
  bulkUpdateRunning={false}
  bulkUpdateDone={0}
  bulkUpdateTotal={0}
  gameConfigMap={gameConfigs}
  userRank={null}
  genericBanners={[]}
  missionHeadline={null}
  myGameRecommendationItems={[]}
  onOpenActivationModal={() => {}}
  onSelectTab={() => {}}
  onOpenExternalUrl={() => {}}
  onUpdateAllGames={() => {}}
  onLaunchBrowserGame={() => {}}
  onToggleBrowserGamePin={toggleBrowserGamePin}
  onTriggerLaunch={() => {}}
  onOpenDownloadModal={() => {}}
  onOpenContextMenu={() => {}}
  onOpenDetail={() => {}}
  formatPlaytime={(seconds) => `${seconds}s`}
/>

<style>
  :global(:root) {
    --dmm-red: #d32f2f;
    --dmm-text-inverse: #ffffff;
  }
</style>
