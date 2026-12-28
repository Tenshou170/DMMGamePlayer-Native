<script lang="ts">
  import { api, formatApiError } from "#lib/api.js";
  import { locale, locales, setLocale, t, type Locale } from "#lib/i18n.svelte";
  import { modalLayer, modalZ } from "#lib/modal-stack.svelte";
  import { notificationConfigLabel } from "#lib/notification-config-label.js";
  import type {
    DiagnosticsReport,
    HardwareInfo,
    HardwareList,
    NotificationConfig,
    NotificationConfigItem,
    D3dStatus,
    RunnerInfo,
    RunnerSettings,
    UmuStatus,
    UserSession,
  } from "#lib/types.js";
  import Button from "./Button.svelte";
  import EnvPresets from "./EnvPresets.svelte";
  import Icon from "./Icon.svelte";
  import LaunchPerformanceOptions from "./LaunchPerformanceOptions.svelte";
  import PrefixTools from "./PrefixTools.svelte";
  import ProtonManager from "./ProtonManager.svelte";
  import ThemedSelect from "./ThemedSelect.svelte";

  function notificationGenreLabel(item: NotificationConfigItem): string {
    return notificationConfigLabel(item.genre, item.label, t);
  }

  let {
    settings = $bindable(),
    settingsTab,
    onSelectTab,
    onClose,
    onSave,
    onOpenOnboarding,
    runners = $bindable(),
    umuStatus,
    d3dStatus,
    winetricksStatus,
    diagnostics,
    diagnosticsError,
    onLoadDiagnostics,
    onClearShelfCache,
    settingsBusy,
    onExportSettings,
    onImportSettings,
    userSession,
    storeServicePreferenceSaving,
    serviceRadioVersion,
    onUpdateStoreStartPreference,
    onRequestAdultMode,
    startupPages,
    notificationConfig,
    notificationConfigLoading,
    notificationConfigError,
    onLoadNotificationConfig,
    onAllowAllNotifications,
    onUpdateNotificationPreference,
    hardware,
    refreshingDevices,
    hardwareError,
    deviceAuthBusy,
    deviceAuthError,
    deviceName = $bindable(""),
    deviceAuthCode = $bindable(""),
    onLoadDevices,
    onRemoveDevice,
    onSendDeviceAuthCode,
    onRegisterDevice,
    onSetDeviceAuthAll,
    onSetAccountPlayerPreference,
    onOpenExternalUrl,
    onBrowseGlobalWinePrefix,
    onBrowseDefaultInstallRoot,
    onOpenWinetricksGui,
    onInstallWinetricksVerb,
    onInstallWebview2,
    onResetPrefix,
    onToggleEnvPreset,
  }: {
    settings: RunnerSettings;
    settingsTab: "app" | "device" | "game";
    onSelectTab: (tab: "app" | "device" | "game") => void;
    onClose: () => void;
    onSave: () => void;
    onOpenOnboarding: () => void;
    runners: RunnerInfo[];
    umuStatus: UmuStatus | null;
    d3dStatus: D3dStatus | null;
    winetricksStatus: string;
    diagnostics: DiagnosticsReport | null;
    diagnosticsError: string | null;
    onLoadDiagnostics: () => void;
    onClearShelfCache: () => void;
    settingsBusy: boolean;
    onExportSettings: () => void;
    onImportSettings: () => void;
    userSession: UserSession;
    storeServicePreferenceSaving: boolean;
    serviceRadioVersion: number;
    onUpdateStoreStartPreference: (adult: boolean) => void;
    onRequestAdultMode: (source: "startup") => void;
    startupPages: readonly { value: RunnerSettings["default_page"]; label: string }[];
    notificationConfig: NotificationConfig | null;
    notificationConfigLoading: boolean;
    notificationConfigError: string | null;
    onLoadNotificationConfig: () => void;
    onAllowAllNotifications: () => void;
    onUpdateNotificationPreference: (item: NotificationConfigItem, value: number) => void;
    hardware: HardwareList | null;
    refreshingDevices: boolean;
    hardwareError: string | null;
    deviceAuthBusy: boolean;
    deviceAuthError: string | null;
    deviceName: string;
    deviceAuthCode: string;
    onLoadDevices: () => void;
    onRemoveDevice: (device: HardwareInfo) => void;
    onSendDeviceAuthCode: () => void;
    onRegisterDevice: () => void;
    onSetDeviceAuthAll: (enabled: boolean) => void;
    onSetAccountPlayerPreference: (
      preference: "background" | "minimize",
      enabled: boolean
    ) => void;
    onOpenExternalUrl: (url: string) => void;
    onBrowseGlobalWinePrefix: () => void;
    onBrowseDefaultInstallRoot: () => void;
    onOpenWinetricksGui: () => void;
    onInstallWinetricksVerb: (verb: string) => void;
    onInstallWebview2: () => void;
    onResetPrefix: () => void;
    onToggleEnvPreset: (
      env: Record<string, string>,
      vars: Record<string, string>,
      active: boolean
    ) => void;
  } = $props();

  let newGlobalEnvKey = $state("");
  let newGlobalEnvVal = $state("");
  let showProtonManager = $state(false);

  function addGlobalEnvVar() {
    const key = newGlobalEnvKey.trim();
    if (!key) return;
    settings.extra_env[key] = newGlobalEnvVal.trim();
    newGlobalEnvKey = "";
    newGlobalEnvVal = "";
  }

  function removeGlobalEnvVar(key: string) {
    delete settings.extra_env[key];
  }

  function formatRegisteredAt(value: string | null): string {
    if (!value) return t("registration_date_unknown");
    const parsed = new Date(value);
    return Number.isNaN(parsed.getTime()) ? value : parsed.toLocaleDateString(locale());
  }

  let logText = $state("");
  let logLoading = $state(false);
  let logError = $state<string | null>(null);
  let logLoaded = $state(false);
  let logFolderError = $state<string | null>(null);
  let logLevelFilter = $state<"ALL" | "ERROR" | "WARN" | "INFO" | "DEBUG">("ALL");
  let logCopied = $state(false);
  let logClearing = $state(false);

  const filteredLogText = $derived.by(() => {
    if (logLevelFilter === "ALL" || !logText) return logText;
    return logText
      .split("\n")
      .filter((line) => line.trimStart().split(/\s+/)[1] === logLevelFilter)
      .join("\n");
  });

  async function loadLog() {
    logLoading = true;
    logError = null;
    try {
      logText = await api.readLogTail(300);
      logLoaded = true;
    } catch (error) {
      logError = formatApiError(error);
    } finally {
      logLoading = false;
    }
  }

  async function copyLog() {
    const content = filteredLogText;
    if (!content) return;
    try {
      await navigator.clipboard.writeText(content);
      logCopied = true;
      setTimeout(() => {
        logCopied = false;
      }, 1500);
    } catch (error) {
      logError = formatApiError(error);
    }
  }

  async function clearLogFiles() {
    logClearing = true;
    logError = null;
    try {
      await api.clearLogs();
      logText = "";
    } catch (error) {
      logError = formatApiError(error);
    } finally {
      logClearing = false;
    }
  }

  async function openLogFolder() {
    logFolderError = null;
    try {
      await api.openLogFolder();
    } catch (error) {
      logFolderError = formatApiError(error);
    }
  }

  $effect(() => {
    if (settingsTab === "app" && !logLoaded && !logLoading) void loadLog();
  });
</script>

<div
  class="dmm-modal-backdrop"
  use:modalLayer={"settings"}
  role="dialog"
  aria-modal="true"
  style="z-index: {modalZ('settings')}"
>
  <div class="dmm-settings-dialog">
    <div class="dialog-header">
      <span class="dialog-title">{t("settings_2")}</span>
      <Button variant="icon" onclick={onClose}>
        <Icon name="close" label={t("close")} />
      </Button>
    </div>

    <div class="settings-tabs">
      <button
        type="button"
        class="settings-tab"
        class:active={settingsTab === "app"}
        onclick={() => onSelectTab("app")}>{t("app_settings")}</button
      >
      <button
        type="button"
        class="settings-tab"
        class:active={settingsTab === "device"}
        onclick={() => onSelectTab("device")}>{t("device_settings")}</button
      >
      <button
        type="button"
        class="settings-tab"
        class:active={settingsTab === "game"}
        onclick={() => onSelectTab("game")}>{t("game_settings")}</button
      >
    </div>

    <div class="dialog-body settings-body">
      {#if settingsTab === "app"}
        <!-- Display language -->
        <section class="settings-section">
          <h4 class="settings-section-title">{t("display")}</h4>
          <div class="settings-form-row settings-form-section">
            <label for="language-select" class="form-lbl">{t("display_language")}</label>
            <ThemedSelect
              id="language-select"
              class="settings-select"
              options={locales.map((entry) => ({ value: entry.code, label: t(entry.label) }))}
              value={locale()}
              onChange={(value) => setLocale(value as Locale)}
            />
            <p class="form-hint">{t("changes_apply_immediately_dmm_game")}</p>
          </div>

          <div class="settings-form-row settings-form-section">
            <label for="theme-select" class="form-lbl">{t("theme")}</label>
            <ThemedSelect
              id="theme-select"
              class="settings-select"
              options={[
                { value: "system", label: t("theme_system") },
                { value: "light", label: t("theme_light") },
                { value: "dark", label: t("theme_dark") },
              ]}
              bind:value={settings.theme}
            />
            <p class="form-hint">{t("theme_hint")}</p>
          </div>

          <div class="settings-form-row settings-form-section">
            <span class="form-lbl">{t("service")}</span>
            <!-- Re-keyed after every attempt, so a cancelled confirmation snaps the radio back. -->
            <div class="settings-radio-row">
              {#key serviceRadioVersion}
                <label class="dialog-check-lbl">
                  <input
                    type="radio"
                    name="store-service"
                    checked={userSession.is_store_start_to_adult !== true}
                    disabled={storeServicePreferenceSaving}
                    onchange={() => onUpdateStoreStartPreference(false)}
                  />
                  <span>DMM GAMES</span>
                </label>
                <label class="dialog-check-lbl">
                  <input
                    type="radio"
                    name="store-service"
                    checked={userSession.is_store_start_to_adult === true}
                    disabled={storeServicePreferenceSaving}
                    onchange={() => onRequestAdultMode("startup")}
                  />
                  <span>FANZA GAMES</span>
                </label>
              {/key}
            </div>
            <p class="form-hint">{t("choose_which_service_the_store")}</p>
            <label class="settings-check" style="margin-top: 6px;">
              <input type="checkbox" bind:checked={settings.skip_fanza_warning} />
              <span>{t("skip_fanza_warning")}</span>
            </label>
          </div>
        </section>

        <!-- 起動: same switch the official 5.5.27 client added to its 設定 -->
        <section class="settings-section">
          <h4 class="settings-section-title">{t("launch")}</h4>
          <div class="settings-form-row settings-form-section">
            <span class="form-lbl">{t("open_on_launch")}</span>
            <div class="settings-radio-row">
              {#each startupPages as page (page.value)}
                <label class="dialog-check-lbl">
                  <input
                    type="radio"
                    name="default-page"
                    checked={settings.default_page === page.value}
                    onchange={() => (settings.default_page = page.value)}
                  />
                  <span>{t(page.label)}</span>
                </label>
              {/each}
            </div>
            <p class="form-hint">{t("the_screen_the_launcher_opens")}</p>
          </div>
          <label class="settings-check">
            <input type="checkbox" bind:checked={settings.hide_window_after_launch} />
            <span>{t("hide_the_dmm_games_player")}</span>
          </label>
          <p class="form-hint">
            {t("hides_this_window_once_a")}
          </p>
          <label class="settings-check">
            <input type="checkbox" bind:checked={settings.hide_launch_advertisements} />
            <span>{t("hide_launch_advertisements")}</span>
          </label>
          <p class="form-hint">{t("hide_launch_advertisements_hint")}</p>
          <label class="settings-check">
            <input type="checkbox" bind:checked={settings.close_to_tray} />
            <span>{t("keep_running_in_the_tray")}</span>
          </label>
          <p class="form-hint">{t("quit_it_from_the_tray")}</p>
          <label class="settings-check">
            <input type="checkbox" bind:checked={settings.autostart_enabled} />
            <span>{t("start_automatically_at_login")}</span>
          </label>
          <label class="settings-check">
            <input type="checkbox" bind:checked={settings.start_hidden} />
            <span>{t("start_in_the_tray")}</span>
          </label>
          <p class="form-hint">{t("autostart_is_registered_as_an")}</p>
          <div class="form-group" style="margin-top: 10px;">
            <label for="speed-limit-select" class="form-lbl">{t("download_speed_limit")}</label>
            <ThemedSelect
              id="speed-limit-select"
              class="settings-select"
              options={[
                { value: "0", label: t("unlimited") },
                { value: "1024", label: "1 MB/s" },
                { value: "2048", label: "2 MB/s" },
                { value: "5120", label: "5 MB/s" },
                { value: "10240", label: "10 MB/s" },
                { value: "25600", label: "25 MB/s" },
                { value: "51200", label: "50 MB/s" },
              ]}
              value={String(settings.download_speed_limit_kbps ?? 0)}
              onChange={(val) => {
                settings.download_speed_limit_kbps = Number(val) || 0;
              }}
            />
          </div>
          <Button variant="flat" onclick={onOpenOnboarding}>
            {t("run_the_first_time_setup")}
          </Button>
        </section>

        <section class="settings-section">
          <h4 class="settings-section-title">{t("notifications")}</h4>
          {#if notificationConfigLoading}
            <p class="form-hint">{t("loading")}</p>
          {:else if notificationConfigError}
            <p class="settings-error">{notificationConfigError}</p>
          {:else if notificationConfig}
            {#if !notificationConfig.has_user_settings}
              <p class="form-hint" role="status">{t("notification_first_time_opt_in")}</p>
            {/if}
            <ul class="notification-config-list">
              {#each notificationConfig.items.filter((item) => item.genre !== "all" && item.genre !== "mail") as item (item.genre)}
                <li>
                <span>{notificationGenreLabel(item)}</span>
                  {#if item.filter_type === "history"}
                    <ThemedSelect
                      class="settings-select"
                      options={[
                        { value: "0", label: t("disabled") },
                        { value: "1", label: t("notification_general_only") },
                        { value: "2", label: t("notification_adult_only") },
                        { value: "3", label: t("notification_general_and_adult") },
                      ]}
                      value={String(item.allowed)}
                      disabled={notificationConfigLoading}
                      ariaLabel={notificationGenreLabel(item)}
                      onChange={(value) => onUpdateNotificationPreference(item, Number(value))}
                    />
                  {:else if item.allow_type === "truefalse"}
                    <ThemedSelect
                      class="settings-select"
                      options={[
                        { value: "0", label: t("disabled") },
                        { value: "1", label: t("enabled") },
                      ]}
                      value={String(item.allowed)}
                      disabled={notificationConfigLoading}
                      ariaLabel={notificationGenreLabel(item)}
                      onChange={(value) => onUpdateNotificationPreference(item, Number(value))}
                    />
                  {:else if item.allow_type === "binary" && item.message_condition === "generalAdult=binary"}
                    <ThemedSelect
                      class="settings-select"
                      options={[
                        { value: "0", label: t("disabled") },
                        { value: "1", label: t("notification_general_only") },
                        { value: "2", label: t("notification_adult_only") },
                        { value: "3", label: t("notification_general_and_adult") },
                      ]}
                      value={String(item.allowed)}
                      disabled={notificationConfigLoading}
                      ariaLabel={notificationGenreLabel(item)}
                      onChange={(value) => onUpdateNotificationPreference(item, Number(value))}
                    />
                  {:else}
                    <strong>
                      {item.allowed > 0
                        ? item.filter_type === "history"
                          ? t("notification_history_enabled")
                          : t("enabled")
                        : t("disabled")}
                    </strong>
                  {/if}
                </li>
              {/each}
            </ul>
          {:else}
            <p class="form-hint">{t("no_new_notifications")}</p>
          {/if}
          <div class="winetricks-buttons-row">
            <Button
              variant="flat"
              disabled={notificationConfigLoading}
              onclick={onLoadNotificationConfig}
            >
              {t("refresh")}
            </Button>
            <Button
              variant="accent"
              disabled={notificationConfigLoading}
              onclick={onAllowAllNotifications}
            >
              {t("allow_all_notifications")}
            </Button>
          </div>
        </section>

        <section class="settings-section">
          <h4 class="settings-section-title">{t("storage")}</h4>
          <p class="form-hint">
            {t("settings_live_in_xdg_config")}
          </p>
          <div class="winetricks-buttons-row">
            <Button variant="flat" onclick={() => void api.openConfigFolder().catch(() => {})}>
              <Icon name="folder" size={14} /> {t("open_settings_folder")}
            </Button>
            <Button variant="flat" onclick={() => void api.openDataFolder().catch(() => {})}>
              <Icon name="folder" size={14} /> {t("open_data_folder")}
            </Button>
            <Button variant="danger" onclick={onClearShelfCache}>
              {t("clear_cache")}
            </Button>
          </div>
          <div class="winetricks-buttons-row">
            <Button variant="flat" disabled={settingsBusy} onclick={onExportSettings}>
              {t("export_settings")}
            </Button>
            <Button variant="flat" disabled={settingsBusy} onclick={onImportSettings}>
              {t("import_settings")}
            </Button>
          </div>
        </section>

        <section class="settings-section">
          <h4 class="settings-section-title">{t("diagnostics")}</h4>
          {#if diagnostics}
            <div class="diagnostics-list">
              <div class="diagnostics-row">
                <span class="form-lbl">{t("version")}</span>
                <span class="diagnostics-value">{diagnostics.app_version}</span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">{t("runner")}</span>
                <span class="diagnostics-value">{diagnostics.runner}</span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">{t("prefix")}</span>
                <span class="diagnostics-value">{diagnostics.prefix}</span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">DXVK / VKD3D</span>
                <span class="diagnostics-value">
                  {#if diagnostics.proton_managed}
                    {t("managed_by_proton")}
                  {:else}
                    {diagnostics.dxvk ? t("dxvk_applied") : t("dxvk_not_installed")} ·
                    {diagnostics.vkd3d ? t("vkd3d_proton_applied") : t("vkd3d_proton_not_installed")}
                  {/if}
                </span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">UMU</span>
                <span class="diagnostics-value">{diagnostics.umu_version ?? t("not_used")}</span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">WoW64</span>
                <span class="diagnostics-value">
                  {diagnostics.wow64_supported ? t("wow64_supported") : t("wow64_not_supported")}
                </span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">{t("session_type")}</span>
                <span class="diagnostics-value">
                  {diagnostics.linux.session_type === "Unknown"
                    ? t("not_detected")
                    : diagnostics.linux.session_type}
                </span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">{t("desktop_environment")}</span>
                <span class="diagnostics-value">
                  {diagnostics.linux.desktop_environment === "Unknown"
                    ? t("not_detected")
                    : diagnostics.linux.desktop_environment}
                </span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">{t("session_display_server")}</span>
                <span class="diagnostics-value">
                  {diagnostics.linux.display_server === "Unknown"
                    ? t("not_detected")
                    : diagnostics.linux.display_server}
                </span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">{t("x11_xwayland_environment")}</span>
                <span class="diagnostics-value">
                  {diagnostics.linux.x11_display_configured ? t("configured") : t("not_configured")}
                </span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">{t("wayland_environment")}</span>
                <span class="diagnostics-value">
                  {diagnostics.linux.wayland_display_configured
                    ? t("configured")
                    : t("not_configured")}
                </span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">{t("gpu_vendors")}</span>
                <span class="diagnostics-value">
                  {diagnostics.linux.gpu_vendors.length > 0
                    ? diagnostics.linux.gpu_vendors.join(", ")
                    : t("not_detected")}
                </span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">{t("vulkan")}</span>
                <span class="diagnostics-value">
                  {#if diagnostics.linux.vulkan === "available"}
                    {t("vulkan_available")}
                  {:else if diagnostics.linux.vulkan === "unavailable"}
                    {t("vulkan_unavailable")}
                  {:else if diagnostics.linux.vulkan === "tool_missing"}
                    {t("vulkan_tool_missing")}
                  {:else if diagnostics.linux.vulkan === "timed_out"}
                    {t("vulkan_probe_timed_out")}
                  {:else}
                    {t("vulkan_probe_failed")}
                  {/if}
                </span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">{t("notification_portal")}</span>
                <span class="diagnostics-value">
                  {diagnostics.linux.notification_portal ? t("available") : t("unavailable")}
                </span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">{t("game_mode_portal")}</span>
                <span class="diagnostics-value">
                  {diagnostics.linux.game_mode_portal ? t("available") : t("unavailable")}
                </span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">{t("diagnostics_tools")}</span>
                <span class="diagnostics-value">
                  GameMode: {diagnostics.linux.gamemode_available ? t("available") : t("unavailable")} ·
                  MangoHud: {diagnostics.linux.mangohud_available ? t("available") : t("unavailable")} ·
                  Gamescope: {diagnostics.linux.gamescope_available ? t("available") : t("unavailable")} ·
                  Winetricks: {diagnostics.linux.winetricks_available ? t("available") : t("unavailable")}
                </span>
              </div>
              <div class="diagnostics-row">
                <span class="form-lbl">{t("diagnostics_32bit_loader")}</span>
                <span class="diagnostics-value">
                  {diagnostics.linux.loader_32bit_available ? t("available") : t("unavailable")}
                </span>
              </div>
            </div>
            {#if diagnostics.linux.vulkan === "unavailable"}
              <p class="form-hint" role="note">{t("vulkan_unavailable_advice")}</p>
            {:else if diagnostics.linux.vulkan === "tool_missing"}
              <p class="form-hint" role="note">{t("vulkan_tool_missing_advice")}</p>
            {:else if diagnostics.linux.vulkan === "timed_out" || diagnostics.linux.vulkan === "probe_failed"}
              <p class="form-hint" role="note">{t("vulkan_probe_failed_advice")}</p>
            {/if}
          {:else}
            {#if diagnosticsError}
              <p class="settings-error" role="alert">
                {t("could_not_read_the_diagnostics")}: {diagnosticsError}
              </p>
            {:else}
              <p class="form-hint">{t("could_not_read_the_diagnostics")}</p>
            {/if}
          {/if}
          <div class="winetricks-buttons-row">
            <Button variant="flat" onclick={onLoadDiagnostics}>
              {t("reload")}
            </Button>
          </div>
          {#if diagnostics?.config_dir}
            <p class="form-hint">{t("config_folder", { path: diagnostics.config_dir })}</p>
          {/if}
        </section>

        <section class="settings-section">
          <h4 class="settings-section-title">{t("log_viewer")}</h4>
          <div class="winetricks-buttons-row">
            <Button variant="flat" onclick={() => void loadLog()} disabled={logLoading}>
              {t("refresh")}
            </Button>
            <Button
              variant="flat"
              onclick={() => void copyLog()}
              disabled={!filteredLogText.trim()}
            >
              {logCopied ? t("log_copied") : t("copy_log")}
            </Button>
            <Button
              variant="danger"
              onclick={() => void clearLogFiles()}
              disabled={logClearing || logLoading}
            >
              {t("clear_logs")}
            </Button>
            <Button variant="flat" onclick={() => void openLogFolder()}>
              <Icon name="folder" size={14} /> {t("open_log_folder")}
            </Button>
            <ThemedSelect
              id="log-level-filter"
              class="settings-select"
              options={[
                { value: "ALL", label: t("log_level_all") },
                { value: "ERROR", label: "ERROR" },
                { value: "WARN", label: "WARN" },
                { value: "INFO", label: "INFO" },
                { value: "DEBUG", label: "DEBUG" },
              ]}
              bind:value={logLevelFilter}
            />
          </div>
          <p class="form-hint">{t("log_retention_hint")}</p>
          {#if logFolderError}
            <p class="settings-error" role="alert">{logFolderError}</p>
          {/if}
          {#if logError}
            <p class="settings-error" role="alert">
              {t("could_not_read_the_log", { detail: logError })}
            </p>
          {:else if logLoading}
            <p class="form-hint">{t("loading")}</p>
          {:else if filteredLogText.trim() === ""}
            <p class="form-hint">{t("no_log_entries")}</p>
          {:else}
            <pre class="log-viewer">{filteredLogText}</pre>
          {/if}
        </section>
      {/if}

      {#if settingsTab === "device"}
        <section class="settings-section">
          <h4 class="settings-section-title">{t("device_authentication")}</h4>
          <div class="settings-status-row">
            <span class="form-lbl">
              {hardware
                ? `${hardware.hardwares.length} / ${hardware.device_auth_limit_num}${t("devices")}`
                : "—"}
            </span>
            <Button variant="flat" disabled={refreshingDevices} onclick={onLoadDevices}>
              {refreshingDevices ? t("updating_2") : t("refresh")}
            </Button>
          </div>
          {#if refreshingDevices && !hardware}
            <p class="form-hint">{t("loading")}</p>
          {:else if hardwareError}
            <p class="settings-error">{hardwareError}</p>
          {:else if hardware && hardware.hardwares.length > 0}
            <ul class="device-list">
              {#each hardware.hardwares as device (device.id)}
                <li>
                  <span class="device-name">
                    {device.name || t("authenticated_device")}
                    {#if device.id}<code>{device.id}</code>{/if}
                  </span>
                  <span class="device-meta">
                    <span>{formatRegisteredAt(device.registered_at)}</span>
                    {#if device.place}<span>{device.place}</span>{/if}
                    {#if device.ip}<code>{device.ip}</code>{/if}
                    <strong class:ok={device.is_authenticated}>
                      {device.is_authenticated ? t("authenticated") : t("not_authenticated")}
                    </strong>
                  </span>
                  <Button
                    variant="danger"
                    size="sm"
                    disabled={deviceAuthBusy}
                    onclick={() => onRemoveDevice(device)}
                  >
                    {t("remove")}
                  </Button>
                </li>
              {/each}
            </ul>
            {#if hardware.hardwares.length >= hardware.device_auth_limit_num}
              <p class="form-hint">
                {t("device_limit_reached_remove_an")}
              </p>
            {/if}
          {:else}
            <p class="form-hint">{t("no_devices_are_registered_to")}</p>
          {/if}
          {#if deviceAuthError}
            <p class="settings-error">{deviceAuthError}</p>
          {/if}
          {#if userSession.email}
            <p class="form-hint">
              {t("device_auth_code_will_be_sent_to", { email: userSession.email })}
            </p>
          {/if}
          <label class="settings-form-row settings-form-section">
            <span class="form-lbl">{t("device_name")}</span>
            <input
              class="settings-text-input"
              bind:value={deviceName}
              autocomplete="off"
              disabled={deviceAuthBusy}
            />
          </label>
          <label class="settings-form-row settings-form-section">
            <span class="form-lbl">{t("authorization_code")}</span>
            <input
              class="settings-text-input"
              bind:value={deviceAuthCode}
              autocomplete="one-time-code"
              disabled={deviceAuthBusy}
            />
          </label>
          <div class="winetricks-buttons-row">
            <Button
              variant="accent"
              disabled={
                deviceAuthBusy ||
                !userSession.email ||
                (!!hardware && hardware.hardwares.length >= hardware.device_auth_limit_num)
              }
              onclick={onSendDeviceAuthCode}
            >
              {t("send_authorization_code")}
            </Button>
            <Button
              variant="primary"
              disabled={
                deviceAuthBusy ||
                !deviceName.trim() ||
                !deviceAuthCode.trim() ||
                (!!hardware && hardware.hardwares.length >= hardware.device_auth_limit_num)
              }
              onclick={onRegisterDevice}
            >
              {t("authenticate_device")}
            </Button>
          </div>
        </section>

        <section class="settings-section">
          <h4 class="settings-section-title">{t("device_information")}</h4>
          <label class="settings-status-row">
            <span>{t("all_device_authentication")}</span>
            <input
              type="checkbox"
              checked={userSession.is_device_authentication_all ?? false}
              disabled={deviceAuthBusy}
              onchange={(event) => onSetDeviceAuthAll(event.currentTarget.checked)}
            />
          </label>
          <p class="form-hint">
            {t("this_client_sends_the_same")} <code>win</code>
            {t("device_information_manage_and_remove")}
          </p>
          <label class="settings-status-row">
            <span>{t("allow_background_process")}</span>
            <input
              type="checkbox"
              checked={userSession.is_allow_background_process ?? false}
              disabled={deviceAuthBusy || !userSession.access_token}
              onchange={(event) =>
                onSetAccountPlayerPreference("background", event.currentTarget.checked)}
            />
          </label>
          <label class="settings-status-row">
            <span>{t("allow_minimize_on_launch")}</span>
            <input
              type="checkbox"
              checked={userSession.is_allow_minimize_on_launch ?? false}
              disabled={deviceAuthBusy || !userSession.access_token}
              onchange={(event) =>
                onSetAccountPlayerPreference("minimize", event.currentTarget.checked)}
            />
          </label>
          <p class="form-hint">{t("account_player_settings_hint")}</p>
          <Button
            variant="flat"
            onclick={() => onOpenExternalUrl("https://personal.games.dmm.com/")}
          >
            {t("dmm_account_settings")}
          </Button>
        </section>
      {/if}

      {#if settingsTab === "game"}
        <!-- Runtime -->
        <section class="settings-section">
          <h4 class="settings-section-title">{t("runtime")}</h4>
          <div class="settings-form-row settings-form-section">
            <label for="runner-select" class="form-lbl">{t("wine_proton_runner")}</label>
            <ThemedSelect
              id="runner-select"
              class="settings-select"
              options={runners.map((r) => ({ value: r.path, label: r.name }))}
              bind:value={settings.selected_runner_path}
            />
            <p class="form-hint">{settings.selected_runner_path}</p>
            <div class="winetricks-buttons-row">
              <Button variant="secondary" onclick={() => (showProtonManager = true)}>
                {t("proton_manager")}
              </Button>
            </div>
          </div>

          <label class="settings-check">
            <input type="checkbox" bind:checked={settings.use_umu} />
            <span>{t("launch_proton_through_umu_recommended")}</span>
          </label>
          <p class="form-hint">
            {t("when_umu_run_is_available")}
          </p>
          {#if umuStatus}
            <p class="form-hint">
              {#if umuStatus.available}
                {umuStatus.version
                  ? t("umu_available_v", { version: umuStatus.version })
                  : t("umu_available")}
              {:else if umuStatus.error}
                {t("umu_unusable", { detail: umuStatus.error })}
              {:else}
                {t("umu_not_found_proton_launches")}
              {/if}
            </p>
          {/if}

          <div class="settings-form-row settings-form-section">
            <label for="prefix-input" class="form-lbl">{t("default_wine_prefix_wineprefix")}</label>
            <div class="path-with-buttons">
              <input
                id="prefix-input"
                type="text"
                class="settings-text-input"
                bind:value={settings.default_wine_prefix}
                placeholder="~/.local/share/dmmgp-native/prefixes/default"
              />
              <Button variant="secondary" onclick={onBrowseGlobalWinePrefix}>
                {t("browse")}
              </Button>
            </div>
            <p class="form-hint">{t("shared_wine_drive_used_for")}</p>
          </div>
        </section>

        <!-- Install location -->
        <section class="settings-section">
          <h4 class="settings-section-title">{t("install")}</h4>
          <div class="settings-form-row settings-form-section">
            <label for="install-root-input" class="form-lbl">{t("default_install_location")}</label>
            <div class="path-with-buttons">
              <input
                id="install-root-input"
                type="text"
                class="settings-text-input"
                bind:value={settings.default_install_root}
                placeholder="~/.local/share/dmmgp-native/games"
              />
              <Button variant="secondary" onclick={onBrowseDefaultInstallRoot}>
                {t("browse")}
              </Button>
            </div>
            <p class="form-hint">
              {t("new_games_are_installed_into")}
            </p>
          </div>
        </section>

        <!-- Global Launch Wrapper & Environment Presets -->
        <section class="settings-section">
          <h4 class="settings-section-title">{t("global_launch_env_presets")}</h4>
          <EnvPresets
            wrapperId="global-wrapper-input"
            wrapper={settings.custom_wrapper}
            extraEnv={settings.extra_env}
            onChangeWrapper={(next) => {
              settings.custom_wrapper = next;
            }}
            onToggleEnvPreset={(vars, active) => onToggleEnvPreset(settings.extra_env, vars, active)}
            wrapperLabel={t("launch_command_wrapper_command")}
            wrapperPlaceholder={t("e_g_gamemoderun_command")}
            presetsLabel={t("env_presets")}
            japaneseLocaleLabel={t("japanese_locale")}
            hidrawLabel={t("hidraw_controller")}
          />
          <div class="settings-form-row settings-form-section">
            <span class="form-lbl">{t("performance_options")}</span>
            <LaunchPerformanceOptions
              options={settings.performance_options}
              availability={diagnostics
                ? {
                    gamemode: diagnostics.linux.gamemode_available,
                    mangohud: diagnostics.linux.mangohud_available,
                    gamescope: diagnostics.linux.gamescope_available,
                    wayland: diagnostics.linux.wayland_display_configured,
                    wow64:
                      runners.find((r) => r.path === settings.selected_runner_path)
                        ?.wow64_supported ?? diagnostics.wow64_supported,
                  }
                : undefined}
              onChange={(options) => (settings.performance_options = options)}
              labels={{
                gamemode: t("use_gamemode"),
                mangohud: t("use_mangohud"),
                gamescope: t("use_gamescope"),
                gamescopeWidth: t("gamescope_width"),
                gamescopeHeight: t("gamescope_height"),
                gamescopeFps: t("gamescope_fps_limit"),
                gamescopeFullscreen: t("gamescope_fullscreen"),
                fpsLimit: t("fps_limit"),
                hdr: t("enable_hdr"),
                wayland: t("enable_wayland"),
                wow64: t("enable_wow64"),
                notInstalled: t("tool_not_installed"),
              }}
            />
          </div>
          <div class="settings-form-row settings-form-section">
            <label class="settings-check">
              <input
                type="checkbox"
                bind:checked={settings.discord_rich_presence_enabled}
              />
              <span>{t("discord_rich_presence")}</span>
            </label>
            <p class="form-hint">{t("discord_rich_presence_hint")}</p>
          </div>
          <div class="settings-form-row settings-form-section">
            <span class="form-lbl">{t("environment_variables")}</span>
            <div class="env-table">
              {#each Object.entries(settings.extra_env) as [key, value]}
                <div class="env-row">
                  <span class="env-key">{key}</span>
                  <span class="env-eq">=</span>
                  <span class="env-val">{value}</span>
                  <Button
                    variant="danger"
                    size="sm"
                    iconOnly
                    aria-label={t("remove")}
                    onclick={() => removeGlobalEnvVar(key)}
                  >
                    <Icon name="close" label={t("close")} />
                  </Button>
                </div>
              {/each}
              <div class="env-add-row">
                <input
                  type="text"
                  placeholder={t("variable_name_e_g_dxvk")}
                  class="env-input"
                  bind:value={newGlobalEnvKey}
                />
                <span class="env-eq">=</span>
                <input
                  type="text"
                  placeholder={t("value_e_g_fps")}
                  class="env-input"
                  bind:value={newGlobalEnvVal}
                />
                <Button variant="accent" size="sm" onclick={addGlobalEnvVar}>
                  {t("add")}
                </Button>
              </div>
            </div>
          </div>
          <p class="form-hint">
            {t("global_launch_env_hint")}
          </p>
        </section>

        <!-- Shared Prefix Components & Tools -->
        <PrefixTools
          {d3dStatus}
          statusMessage={winetricksStatus}
          {onOpenWinetricksGui}
          onInstallVerb={onInstallWinetricksVerb}
          {onInstallWebview2}
          onOpenPrefixFolder={() => void api.openPrefixFolder()}
          {onResetPrefix}
          labels={{
            components: t("components"),
            tools: t("tools"),
            cjkfonts: t("japanese_fonts_cjkfonts"),
            webview2: t("webview2_runtime"),
            openWinetricksGui: t("open_winetricks_gui"),
            recreatePrefix: t("recreate_prefix"),
            openPrefixFolder: t("open_prefix_folder"),
            backupSavedata: t("backup_savedata"),
            openBackupsFolder: t("open_backups_folder"),
            loading: t("loading"),
            protonManaged: t("proton_applies_dxvk_vkd3d_automatically"),
            dxvkApplied: t("dxvk_applied"),
            dxvkNotInstalled: t("dxvk_not_installed"),
            vkd3dApplied: t("vkd3d_proton_applied"),
            vkd3dNotInstalled: t("vkd3d_proton_not_installed"),
            targetPrefix: d3dStatus ? t("target_prefix", { path: d3dStatus.prefix }) : "",
          }}
        />
      {/if}
    </div>

    <div class="dialog-footer">
      <Button variant="secondary" onclick={onClose}>
        {t("cancel_2")}
      </Button>
      <Button variant="primary" onclick={onSave}>
        {t("save_settings")}
      </Button>
    </div>
  </div>
</div>

{#if showProtonManager}
  <ProtonManager
    {runners}
    onRunnersChanged={async () => {
      runners = await api.scanRunners();
    }}
    onClose={() => (showProtonManager = false)}
  />
{/if}

<style>
  .settings-tabs {
    display: flex;
    gap: 22px;
    padding: 0 18px;
    border-bottom: 1px solid var(--dmm-gray-border);
    background-color: var(--dmm-surface);
  }

  .settings-tab {
    height: var(--dmm-control-h);
    background: transparent;
    border: none;
    border-bottom: 2px solid transparent;
    padding: 0 2px;
    font-size: 12px;
    color: var(--dmm-text-muted);
    cursor: pointer;
  }

  .settings-tab.active {
    color: var(--dmm-text-main);
    border-bottom-color: var(--dmm-orange);
  }

  .settings-radio-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 18px;
  }

  .settings-radio-row input[type="radio"],
  .settings-status-row input[type="checkbox"] {
    width: 14px;
    height: 14px;
    flex: 0 0 auto;
    accent-color: var(--dmm-action-bg);
  }

  .settings-status-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    font-size: 12px;
  }

  .diagnostics-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
  }

  .log-viewer {
    margin: 0;
    padding: 8px;
    max-height: 220px;
    overflow: auto;
    border: 1px solid var(--dmm-gray-border);
    border-radius: 4px;
    background: var(--dmm-surface-sunken);
    font-family: var(--dmm-font-mono);
    font-size: 11px;
    line-height: 1.45;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: text;
  }

  .diagnostics-row {
    display: flex;
    gap: 10px;
    justify-content: space-between;
  }

  .diagnostics-value {
    text-align: right;
    overflow-wrap: anywhere;
  }

  .settings-error {
    font-size: 12px;
    color: var(--dmm-danger);
    margin: 0;
  }

  .device-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    font-size: 12px;
  }

  .device-list li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    border-bottom: 1px solid var(--dmm-gray-border);
    padding-bottom: 6px;
  }

  .notification-config-list {
    list-style: none;
    margin: 0 0 10px;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
  }

  .notification-config-list li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(180px, 1.25fr);
    align-items: center;
    gap: 10px;
    border-bottom: 1px solid var(--dmm-gray-border);
    padding-bottom: 5px;
  }

  .notification-config-list li > :first-child {
    min-width: 0;
  }

  .device-name {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    flex: 1 1 150px;
  }

  .device-name code {
    font-size: 11px;
    color: var(--dmm-text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .device-meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    font-size: 11px;
    color: var(--dmm-text-muted);
    flex: 1 1 150px;
  }

  .ok {
    color: var(--dmm-success-text);
  }
</style>
