<script lang="ts">
  import { t } from "#lib/i18n.svelte";
  import { onMount } from "svelte";
  import { api, formatApiError } from "#lib/api.js";
  import Button from "./Button.svelte";
  import type { UserSession, DeletedGame } from "#lib/types.js";

  let {
    session,
    isAdult = false,
    onOpenExternal,
  }: {
    session: UserSession;
    /** FANZA has its own お客様情報 host; the DMM one shows DMM GAMES' service info. */
    isAdult?: boolean;
    onOpenExternal: (url: string) => void;
  } = $props();

  /** The official お客様情報 page only shows the profile and a 削除したマイゲーム row. */
  let accountUrl = $derived(
    isAdult ? "https://personal.games.dmm.co.jp/" : "https://personal.games.dmm.com/"
  );
  let profileUrl = $derived(
    isAdult
      ? "https://personal.games.dmm.co.jp/profile/regist/"
      : "https://personal.games.dmm.com/profile/regist/"
  );

  let deletedGames = $state<DeletedGame[]>([]);
  let deletedLoading = $state(true);
  let deletedOpen = $state(false);
  let restoring = $state<string | null>(null);
  let restoreError = $state<string | null>(null);

  /** A slow/stalled call must not leave the panel on "読み込み中…" forever. */
  function withTimeout<T>(promise: Promise<T>, fallback: T, ms = 15000): Promise<T> {
    return Promise.race([
      promise,
      new Promise<T>((resolve) => setTimeout(() => resolve(fallback), ms)),
    ]);
  }

  async function loadDeleted() {
    deletedLoading = true;
    try {
      deletedGames = await withTimeout(
        api.getDeletedGames().catch(() => [] as DeletedGame[]),
        [] as DeletedGame[]
      );
    } finally {
      deletedLoading = false;
    }
  }

  async function restore(productId: string) {
    restoring = productId;
    restoreError = null;
    try {
      await api.restoreGame(productId);
      deletedGames = deletedGames.filter((g) => g.product_id !== productId);
      if (deletedGames.length === 0) deletedOpen = false;
    } catch (e) {
      restoreError = typeof e === "string" ? e : t("restore_failed");
    } finally {
      restoring = null;
    }
  }

  onMount(loadDeleted);
</script>

<div class="mypage">
  <h2 class="page-title">{t("account")}</h2>

  <section class="card profile">
    <dl class="rows">
      <dt>{t("nickname")}</dt>
      <dd>{session.nickname || "—"}</dd>
      <dt>{t("email")}</dt>
      <dd>{session.email || "—"}</dd>
      <dt>DMM GAMES ID</dt>
      <dd>{session.games_id || "—"}</dd>
    </dl>
  </section>

  <div class="actions">
    <Button variant="secondary" onclick={() => onOpenExternal(accountUrl)}>
      {t("view_dmm_account_info")}
    </Button>
    <Button variant="secondary" onclick={() => onOpenExternal(profileUrl)}>
      {t("edit_profile")}
    </Button>
  </div>

  <section class="card">
    <div class="card-row">
      <h3>{t("deleted_my_games")}</h3>
      <Button
        variant="secondary"
        size="sm"
        disabled={deletedLoading}
        onclick={() => (deletedOpen = !deletedOpen)}
      >
        {deletedOpen ? t("close") : t("view_list")}
      </Button>
    </div>

    {#if deletedOpen}
      {#if restoreError}
        <p class="error-text">{restoreError}</p>
      {/if}
      {#if deletedLoading}
        <p class="muted">{t("loading")}</p>
      {:else if deletedGames.length > 0}
        <ul class="deleted-list">
          {#each deletedGames as game (game.product_id)}
            <li>
              <img src={game.image_url || "/dmm-assets/images/games_logo.png"} alt={game.title} />
              <span class="name">{game.title}</span>
              <Button
                variant="secondary"
                size="sm"
                disabled={restoring === game.product_id}
                onclick={() => restore(game.product_id)}
              >
                {restoring === game.product_id ? t("restoring") : t("restore")}
              </Button>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="muted">{t("no_deleted_games")}</p>
      {/if}
    {/if}
  </section>
</div>

<style>
  .mypage {
    width: 100%;
    max-width: 760px;
    margin: 0 auto;
    padding: 28px 24px 40px;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  .page-title {
    margin: 0;
    font-size: 20px;
    font-weight: 400;
    color: var(--dmm-text-main);
    letter-spacing: 0.02em;
  }
  .card {
    background: var(--dmm-surface);
    padding: 22px 28px;
  }
  .profile {
    padding: 28px 40px;
  }
  .rows {
    display: grid;
    grid-template-columns: 150px 1fr;
    gap: 12px 16px;
    margin: 0;
    font-size: 13px;
  }
  .rows dt {
    color: var(--dmm-text-muted);
  }
  .rows dd {
    margin: 0;
    color: var(--dmm-text-main);
    word-break: break-all;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    align-items: center;
    gap: var(--dmm-control-gap);
  }
  .card-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }
  .card-row h3 {
    margin: 0;
    font-size: 13px;
    font-weight: 400;
    color: var(--dmm-text-muted);
  }
  .card-row + .deleted-list,
  .card-row + .muted,
  .card-row + .error-text {
    margin-top: 16px;
  }
  .deleted-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .deleted-list li {
    display: flex;
    align-items: center;
    gap: 10px;
    border-bottom: 1px solid var(--dmm-gray-border);
    padding-bottom: 8px;
  }
  .deleted-list img {
    width: 44px;
    height: 44px;
    object-fit: cover;
    border-radius: 4px;
  }
  .deleted-list .name {
    flex: 1;
    font-size: 13px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .muted {
    font-size: 12px;
    color: var(--dmm-text-muted);
    margin: 0;
  }
  .error-text {
    font-size: 12px;
    color: var(--dmm-danger);
    margin: 0;
  }
</style>
