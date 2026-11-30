<script lang="ts">
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { rankGaugePercent } from "#lib/gameMeta.js";
  import { t } from "#lib/i18n.svelte";
  import { APP_DISPLAY_NAME } from "#lib/window-title.js";
  import type { UserRankInfo, UserSession } from "#lib/types.js";

  type TopTab = "store" | "mygames" | "gamelist" | "subscription" | "mission" | "mypage";

  interface Props {
    activeTab: TopTab;
    reloading: boolean;
    showNotificationsModal: boolean;
    unreadNotifications: number;
    userSession: UserSession;
    userRank: UserRankInfo | null;
    showUserDropdown: boolean;
    userMenuAnchor: { top: number; right: number };
    userMenuWrapEl: HTMLElement | null;
    isAdultMode: boolean;
    dmmClientVersion: string;
    versionSuccessMsg: string;
    onReload: () => void;
    onSelectTab: (tab: TopTab) => void;
    onOpenNotifications: () => void;
    onOpenCoupons: () => void;
    onRefreshUserInfo: () => void;
    onShowPurchaseDisabled: () => void;
    onOpenExternalUrl: (url: string) => void;
    onToggleUserMenu: (event: MouseEvent) => void;
    onCloseUserDropdown: () => void;
    onOpenSettings: () => void;
    onShowAbout: (message: string) => void;
    onLogout: () => void;
    onOpenLogin: () => void;
    onSetAdultMode: (adult: boolean) => void;
    onRequestAdultMode: () => void;
    supportUrl: () => string;
  }

  let {
    activeTab,
    reloading,
    showNotificationsModal,
    unreadNotifications,
    userSession,
    userRank,
    showUserDropdown,
    userMenuAnchor,
    userMenuWrapEl = $bindable(),
    isAdultMode,
    dmmClientVersion,
    versionSuccessMsg,
    onReload,
    onSelectTab,
    onOpenNotifications,
    onOpenCoupons,
    onRefreshUserInfo,
    onShowPurchaseDisabled,
    onOpenExternalUrl,
    onToggleUserMenu,
    onCloseUserDropdown,
    onOpenSettings,
    onShowAbout,
    onLogout,
    onOpenLogin,
    onSetAdultMode,
    onRequestAdultMode,
    supportUrl,
  }: Props = $props();
</script>

<!-- Top Navigation Bar matching DMM Official Layout (Dark #231F20) -->
<header class="dmm-topbar">
  <div class="topbar-left">
    <!-- Reload Button C -->
    <button
      type="button"
      class="topbar-reload-btn"
      class:reloading
      disabled={reloading}
      title={t("reload")}
      aria-label={t("reload")}
      aria-busy={reloading}
      onclick={onReload}
    >
      <svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor">
        <path
          d="M12 4V1L8 5l4 4V6c3.31 0 6 2.69 6 6 0 1.01-.25 1.97-.7 2.8l1.46 1.46A7.93 7.93 0 0020 12c0-4.42-3.58-8-8-8zm0 14c-3.31 0-6-2.69-6-6 0-1.01.25-1.97.7-2.8L5.24 7.74A7.93 7.93 0 004 12c0 4.42 3.58 8 8 8v3l4-4-4-4v3z"
        />
      </svg>
    </button>

    <!-- Main Tabs (Internal Navigation Only - No external kicking!) -->
    <nav class="topbar-tabs">
      <button
        type="button"
        class="topbar-tab"
        class:active={activeTab === "mygames"}
        onclick={() => onSelectTab("mygames")}
      >
        {t("my_games")}
      </button>
      <button
        type="button"
        class="topbar-tab"
        class:active={activeTab === "store"}
        onclick={() => onSelectTab("store")}
      >
        {t("store")}
      </button>
      <button
        type="button"
        class="topbar-tab"
        class:active={activeTab === "gamelist"}
        onclick={() => onSelectTab("gamelist")}
      >
        {t("catalog")}
      </button>
      <button
        type="button"
        class="topbar-tab"
        class:active={activeTab === "subscription"}
        onclick={() => onSelectTab("subscription")}
      >
        {t("subscription")}
      </button>
    </nav>
  </div>

  <!-- Topbar Right Utilities & Profile -->
  <div class="topbar-right">
    <!-- Mission Icon -->
    <button
      type="button"
      class="topbar-icon-item"
      class:active={activeTab === "mission"}
      title={t("missions")}
      onclick={() => onSelectTab("mission")}
    >
      <span class="topbar-glyph"><Icon name="gift" /></span>
      <span class="glyph-label">{t("missions")}</span>
    </button>

    <!-- Notification Bell -->
    <button
      type="button"
      class="topbar-icon-item"
      class:active={showNotificationsModal}
      title={t("notifications")}
      onclick={onOpenNotifications}
    >
      <span class="topbar-glyph"><Icon name="bell" /></span>
      <span class="glyph-label">{t("notifications")}</span>
      {#if unreadNotifications > 0}
        <span class="red-badge">{unreadNotifications}</span>
      {/if}
    </button>

    <!-- Coupon -->
    <button
      type="button"
      class="topbar-icon-item"
      title={t("coupons")}
      onclick={onOpenCoupons}
    >
      <span class="topbar-glyph"><Icon name="tag" /></span>
      <span class="glyph-label">{t("coupons")}</span>
    </button>

    <!-- Points Hover Popover (matching official client) -->
    <div class="points-popover-wrap">
      <div class="topbar-icon-item points-trigger" title={t("points")}>
        <span class="topbar-glyph"><Icon name="coin" /></span>
        <span class="glyph-label">{t("points")}</span>
      </div>
      <div class="points-popover-menu">
        <div class="points-popover-section">
          <div class="points-popover-heading">{t("dmm_points")}</div>
          <div class="points-popover-row">
            <span class="points-popover-val">{userSession.point ?? 0} pt</span>
            <button
              type="button"
              class="points-popover-refresh"
              onclick={onRefreshUserInfo}
            >
              {t("refresh")}
            </button>
          </div>
          <Button variant="primary" fullWidth onclick={onShowPurchaseDisabled}>
            {t("top_up")}
          </Button>
          <button
            type="button"
            class="points-popover-link"
            onclick={() => onOpenExternalUrl("https://point.dmm.com/history")}
          >
            {t("history_expiry")}
          </button>
        </div>
      </div>
    </div>

    <!-- Basket / Cart (explains disabled marketplace & links to official store) -->
    <button
      type="button"
      class="topbar-icon-item"
      title={t("basket")}
      onclick={onShowPurchaseDisabled}
    >
      <span class="topbar-glyph"><Icon name="cart" /></span>
      <span class="glyph-label">{t("basket")}</span>
    </button>

    <!-- User Profile Chip with Live Popover Menu -->
    {#if userSession.access_token || userSession.nickname}
      <div class="topbar-user-wrap" bind:this={userMenuWrapEl}>
        <button
          type="button"
          class="topbar-user-btn"
          class:active={showUserDropdown}
          onclick={onToggleUserMenu}
        >
          {#if userSession.avatar_image_url}
            <img src={userSession.avatar_image_url} alt="Avatar" class="topbar-avatar-img" />
          {:else}
            <div class="topbar-avatar-circle">
              {userSession.nickname ? userSession.nickname.slice(0, 1) : "T"}
            </div>
          {/if}
          <span class="topbar-username">{userSession.nickname || "Tenshou170"}</span>
          <span class="topbar-chevron">▼</span>
        </button>

        <!-- Authentic DMM Profile Popover -->
        {#if showUserDropdown}
          <div
            class="dmm-popover-menu"
            style={`top:${userMenuAnchor.top}px;right:${userMenuAnchor.right}px`}
          >
            <!-- Header Rank Card -->
            <div class="popover-rank-box">
              <div class="rank-name-row">
                <div class="rank-badge-icon">
                  {#if userRank?.current_rank.image_url}
                    <img src={userRank.current_rank.image_url} alt="" class="rank-badge-img" />
                  {/if}
                  <span>{userRank?.current_rank.name ?? "—"}</span>
                </div>
                <button
                  type="button"
                  class="ext-btn"
                  onclick={() => onSelectTab("mypage")}
                >
                  ↗
                </button>
              </div>
              <div class="rank-progress-sub">
                {userRank ? userRank.text_message : t("could_not_load_rank_information")}
              </div>
              <div
                class="rank-gauge-track"
                role="progressbar"
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={userRank ? Math.round(rankGaugePercent(userRank)) : 0}
              >
                <div
                  class="rank-gauge-fill"
                  style={`width:${userRank ? rankGaugePercent(userRank) : 0}%`}
                ></div>
              </div>
              <div class="rank-points-sub">
                <span>{t("gr_points")}</span>
                <span class="points-val">
                  {userRank ? userRank.available_games_rank_point : 0}
                </span>
              </div>
            </div>

            <!-- Menu Items -->
            <div class="popover-items-list">
              <div class="popover-section-label">{t("account")}</div>
              <button
                type="button"
                class="popover-row-btn"
                onclick={() => {
                  onCloseUserDropdown();
                  onSelectTab("mypage");
                }}
              >
                <span>{t("profile")}</span>
              </button>
              <button
                type="button"
                class="popover-row-btn"
                onclick={() => {
                  onCloseUserDropdown();
                  onOpenExternalUrl(supportUrl());
                }}
              >
                <span>{t("support")}</span>
                <span class="ext-icon">🗗</span>
              </button>
              <button
                type="button"
                class="popover-row-btn"
                onclick={() => {
                  onCloseUserDropdown();
                  onOpenSettings();
                }}
              >
                <span>{t("settings_2")}</span>
              </button>
              <button
                type="button"
                class="popover-row-btn"
                onclick={() => {
                  onCloseUserDropdown();
                  onOpenNotifications();
                }}
              >
                <span>{t("release_notes")}</span>
                <span class="ext-icon">🗗</span>
              </button>
              <button
                type="button"
                class="popover-row-btn"
                onclick={() =>
                  onShowAbout(
                    `${APP_DISPLAY_NAME}\n${t("dmm_client_version")}: v${dmmClientVersion}`,
                  )}
              >
                <span>{t("about_dmm_games_player")}</span>
              </button>
            </div>

            <!-- Logout Button -->
            <div class="popover-bottom-action">
              <button type="button" class="popover-logout-btn" onclick={onLogout}>
                {t("log_out")}
              </button>
            </div>
          </div>
        {/if}
      </div>
    {:else}
      <button type="button" class="topbar-login-pill" onclick={onOpenLogin}>
        {t("log_in")}
      </button>
    {/if}

    <!-- General vs FANZA Mode Switcher Pill -->
    <div class="topbar-switcher-pill">
      <button
        type="button"
        class="switch-side"
        class:active={!isAdultMode}
        onclick={() => onSetAdultMode(false)}
      >
        DMM GAMES
      </button>
      <button
        type="button"
        class="switch-side"
        class:active={isAdultMode}
        onclick={onRequestAdultMode}
      >
        FANZA GAMES
      </button>
    </div>
  </div>
</header>

<!-- Notification Banner for Version Update -->
{#if versionSuccessMsg}
  <div class="version-success-banner">
    {versionSuccessMsg}
  </div>
{/if}

<style>
  .dmm-topbar {
    height: 48px;
    background-color: var(--dmm-chrome-bg);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 16px;
    z-index: 50;
    flex-shrink: 0;
  }

  .topbar-left {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .topbar-reload-btn {
    background: transparent;
    border: none;
    color: var(--dmm-chrome-text-muted);
    display: flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    flex-shrink: 0;
    cursor: pointer;
    padding: 4px;
    border-radius: 4px;
  }

  .topbar-reload-btn:hover:not(:disabled) {
    color: var(--dmm-chrome-text);
    background: var(--dmm-chrome-hover);
  }

  .topbar-reload-btn.reloading {
    color: var(--dmm-chrome-text);
    cursor: default;
  }

  .topbar-reload-btn.reloading svg {
    animation: topbar-reload-spin 0.9s linear infinite;
  }

  @keyframes topbar-reload-spin {
    to {
      transform: rotate(360deg);
    }
  }

  .topbar-tabs {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .topbar-tab {
    display: inline-flex;
    align-items: center;
    height: var(--dmm-control-h);
    background: transparent;
    border: none;
    color: var(--dmm-chrome-text-muted);
    font-size: 13px;
    font-weight: 500;
    padding: 0 14px;
    border-radius: var(--dmm-control-radius);
    white-space: nowrap;
    flex-shrink: 0;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .topbar-tab:hover {
    color: var(--dmm-chrome-text);
    background-color: var(--dmm-chrome-hover);
  }

  .topbar-tab.active {
    background-color: var(--dmm-chrome-text);
    color: var(--dmm-chrome-bg);
    font-weight: bold;
  }

  .topbar-right {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-shrink: 0;
  }

  .topbar-icon-item {
    position: relative;
    background: transparent;
    border: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    flex-shrink: 0;
    white-space: nowrap;
    cursor: pointer;
    color: var(--dmm-chrome-text-muted);
    padding: 2px 4px;
  }

  .topbar-glyph {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 16px;
    font-size: 14px;
  }

  .glyph-label {
    font-size: 9px;
    color: var(--dmm-chrome-text-muted);
    margin-top: 1px;
  }

  .red-badge {
    position: absolute;
    top: -2px;
    right: 0px;
    background-color: var(--dmm-red);
    color: var(--dmm-text-inverse);
    font-size: 9px;
    font-weight: bold;
    padding: 1px 4px;
    border-radius: 8px;
  }

  .topbar-user-wrap {
    position: relative;
  }

  .topbar-user-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    background: transparent;
    border: none;
    color: var(--dmm-chrome-text);
    cursor: pointer;
    padding: 4px 8px;
    border-radius: 20px;
    transition: background-color 0.15s;
  }

  .topbar-user-btn:hover,
  .topbar-user-btn.active {
    background-color: var(--dmm-chrome-hover);
  }

  .topbar-avatar-img {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    object-fit: cover;
  }

  .topbar-avatar-circle {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    background-color: var(--dmm-red);
    color: var(--dmm-chrome-text);
    font-size: 12px;
    font-weight: bold;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .topbar-username {
    font-size: 13px;
    font-weight: 500;
  }

  .topbar-chevron {
    font-size: 8px;
    color: var(--dmm-chrome-text-muted);
  }

  .topbar-login-pill {
    height: var(--dmm-control-h);
    background-color: var(--dmm-blue);
    color: var(--dmm-text-inverse);
    border: none;
    padding: 0 16px;
    border-radius: 14px;
    font-size: 12px;
    font-weight: bold;
    cursor: pointer;
  }

  .topbar-switcher-pill {
    display: flex;
    background-color: var(--dmm-chrome-bg);
    border: 1px solid var(--dmm-chrome-border);
    border-radius: 20px;
    padding: 2px;
  }

  .switch-side {
    background: transparent;
    border: none;
    color: var(--dmm-chrome-text-muted);
    font-size: 11px;
    font-weight: bold;
    padding: 3px 10px;
    border-radius: 14px;
    cursor: pointer;
  }

  .switch-side.active {
    background-color: var(--dmm-chrome-text);
    color: var(--dmm-chrome-bg);
  }

  .version-success-banner {
    background-color: var(--dmm-success-bg);
    color: var(--dmm-success-text);
    text-align: center;
    padding: 6px;
    font-size: 12px;
    font-weight: bold;
  }

  .dmm-popover-menu {
    position: fixed;
    width: 260px;
    max-width: calc(100vw - 16px);
    max-height: calc(100vh - 16px);
    background-color: var(--dmm-chrome-surface);
    border: 1px solid var(--dmm-chrome-border);
    border-radius: 6px;
    box-shadow: var(--dmm-shadow-chrome-menu);
    z-index: 100;
    display: flex;
    flex-direction: column;
    overflow-y: auto;
    overscroll-behavior: contain;
  }

  .popover-rank-box :global(.rank-gauge-track) {
    margin: 7px 0 2px;
  }

  .popover-rank-box {
    background-color: var(--dmm-chrome-bg);
    padding: 12px 14px;
    border-bottom: 1px solid var(--dmm-chrome-border);
  }

  .rank-name-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .rank-badge-icon {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--dmm-chrome-text);
    font-weight: bold;
    font-size: 13px;
  }

  .ext-btn {
    background: transparent;
    border: none;
    color: var(--dmm-chrome-text-muted);
    font-size: 11px;
    cursor: pointer;
  }

  .rank-progress-sub {
    font-size: 11px;
    color: var(--dmm-chrome-text-muted);
    margin-top: 4px;
  }

  .rank-points-sub {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: var(--dmm-chrome-text-muted);
    margin-top: 6px;
  }

  .points-val {
    color: var(--dmm-chrome-text);
    font-weight: bold;
  }

  .popover-items-list {
    display: flex;
    flex-direction: column;
    padding: 6px 0;
  }

  .popover-section-label {
    font-size: 11px;
    color: var(--dmm-chrome-text-muted);
    padding: 6px 14px 2px;
  }

  .popover-row-btn {
    background: transparent;
    border: none;
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 14px;
    color: var(--dmm-chrome-text-muted);
    font-size: 13px;
    cursor: pointer;
    text-align: left;
  }

  .popover-row-btn:hover {
    background-color: var(--dmm-chrome-hover);
    color: var(--dmm-chrome-text);
  }

  .ext-icon {
    font-size: 11px;
    color: var(--dmm-chrome-text-muted);
  }

  .popover-bottom-action {
    padding: 10px 14px;
    border-top: 1px solid var(--dmm-chrome-border);
    background-color: var(--dmm-chrome-bg);
  }

  .popover-logout-btn {
    width: 100%;
    height: var(--dmm-control-h);
    background-color: var(--dmm-chrome-surface);
    color: var(--dmm-chrome-text);
    border: 1px solid var(--dmm-chrome-border-strong);
    border-radius: var(--dmm-control-radius);
    padding: 0 12px;
    font-weight: bold;
    font-size: 13px;
    cursor: pointer;
  }

  .popover-logout-btn:hover {
    background-color: var(--dmm-chrome-hover);
  }
</style>
