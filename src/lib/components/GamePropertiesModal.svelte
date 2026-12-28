<script lang="ts">
  import { api, formatApiError } from "#lib/api.js";
  import { t } from "#lib/i18n.svelte";
  import { modalLayer, modalZ } from "#lib/modal-stack.svelte";
  import type {
    D3dStatus,
    GameCustomConfig,
    GameItem,
    RunnerInfo,
    RunnerSettings,
    GameShortcutState,
    SavedataBackupInfo,
    VerifyResult,
  } from "#lib/types.js";
  import Button from "./Button.svelte";
  import EnvPresets from "./EnvPresets.svelte";
  import Icon from "./Icon.svelte";
  import LaunchPerformanceOptions from "./LaunchPerformanceOptions.svelte";
  import PrefixTools from "./PrefixTools.svelte";
  import ThemedSelect from "./ThemedSelect.svelte";

  let {
    game,
    config = $bindable(),
    settings,
    runners,
    gameD3dStatus,
    gamePrefixBusy = $bindable(false),
    gamePrefixStatus = $bindable(""),
    gameVerifyBusy,
    gameVerifyResult,
    gameVerifyError,
    shortcutBusy,
    gameShortcutState,
    onClose,
    onSave,
    onBrowseInstallDir,
    onVerifyFiles,
    onRepairRedownload,
    onOpenWinetricksGui,
    onInstallWinetricksVerb,
    onResetPrefix,
    onBackupSavedata,
    onCreateDedicatedPrefix,
    onAddShortcut,
    onBrowseWinePrefix,
    onToggleEnvPreset,
  }: {
    game: GameItem;
    config: GameCustomConfig;
    settings: RunnerSettings;
    runners: RunnerInfo[];
    gameD3dStatus: D3dStatus | null;
    gamePrefixBusy: boolean;
    gamePrefixStatus: string;
    gameVerifyBusy: boolean;
    gameVerifyResult: VerifyResult | null;
    gameVerifyError: string | null;
    shortcutBusy: boolean;
    gameShortcutState: GameShortcutState | null;
    onClose: () => void;
    onSave: () => void;
    onBrowseInstallDir: () => void;
    onVerifyFiles: () => void;
    onRepairRedownload: () => void;
    onOpenWinetricksGui: () => void;
    onInstallWinetricksVerb: (verb: string) => void;
    onResetPrefix: () => void;
    onBackupSavedata: () => void;
    onCreateDedicatedPrefix: () => void;
    onAddShortcut: (target: "menu" | "desktop") => void;
    onBrowseWinePrefix: () => void;
    onToggleEnvPreset: (
      env: Record<string, string>,
      vars: Record<string, string>,
      active: boolean
    ) => void;
  } = $props();

  let newEnvKey = $state("");
  let newEnvVal = $state("");
  let steamExportBusy = $state(false);
  let steamExportStatus = $state("");
  let runFilePath = $state("");
  let runFileBusy = $state(false);
  let stopGameBusy = $state(false);
  let savedataBackups = $state<SavedataBackupInfo[] | null>(null);
  let savedataRestoreBusy = $state(false);

  async function handleExportSteamShortcut() {
    steamExportBusy = true;
    steamExportStatus = "";
    try {
      const updated = await api.exportSteamShortcut(
        game.product_id,
        game.title,
        game.package_image_url
      );
      steamExportStatus = t("exported_to_steam", { count: updated.length });
    } catch (error) {
      steamExportStatus = formatApiError(error);
    } finally {
      steamExportBusy = false;
    }
  }

  async function handlePickPrefixFile() {
    try {
      const picked = await api.pickPrefixFile();
      if (picked) runFilePath = picked;
    } catch (error) {
      gamePrefixStatus = formatApiError(error);
    }
  }

  async function handleStopGame() {
    stopGameBusy = true;
    gamePrefixStatus = "";
    try {
      const count = await api.stopGame(game.product_id);
      gamePrefixStatus =
        count > 0
          ? t("stopped_game_processes", { count })
          : t("no_running_game_process");
    } catch (error) {
      gamePrefixStatus = formatApiError(error);
    } finally {
      stopGameBusy = false;
    }
  }

  async function handleRunFileInPrefix() {
    const trimmed = runFilePath.trim();
    if (!trimmed) return;
    runFileBusy = true;
    gamePrefixStatus = "";
    try {
      const pid = await api.runFileInPrefix(game.product_id, trimmed);
      gamePrefixStatus = t("run_file_started", { pid });
    } catch (error) {
      gamePrefixStatus = formatApiError(error);
    } finally {
      runFileBusy = false;
    }
  }

  async function handleLoadSavedataBackups() {
    try {
      savedataBackups = await api.listSavedataBackups(game.product_id);
      if (savedataBackups.length === 0) {
        gamePrefixStatus = t("no_savedata_backups");
      }
    } catch (error) {
      gamePrefixStatus = formatApiError(error);
    }
  }

  async function handleRestoreSavedata(filename: string) {
    savedataRestoreBusy = true;
    gamePrefixStatus = "";
    try {
      await api.restorePrefixSavedata(game.product_id, filename);
      gamePrefixStatus = t("restore_savedata_done", { filename });
    } catch (error) {
      gamePrefixStatus = formatApiError(error);
    } finally {
      savedataRestoreBusy = false;
    }
  }

  let hasOverrides = $derived(
    !!(
      config.runner_path?.trim() ||
      config.wine_prefix?.trim() ||
      config.discrete_gpu ||
      config.performance_options !== null && config.performance_options !== undefined ||
      config.custom_wrapper?.trim() ||
      Object.keys(config.extra_env).length > 0
    )
  );

  function addEnvVar() {
    const key = newEnvKey.trim();
    if (!key) return;
    config.extra_env[key] = newEnvVal.trim();
    newEnvKey = "";
    newEnvVal = "";
  }

  function removeEnvVar(key: string) {
    delete config.extra_env[key];
  }
</script>

<div
  class="dmm-modal-backdrop"
  use:modalLayer={"properties"}
  role="dialog"
  aria-modal="true"
  style="z-index: {modalZ('properties')}"
>
  <div class="dmm-settings-dialog properties-dialog">
    <div class="dialog-header">
      <span class="dialog-title">{t("game_settings_2", { title: game.title })}</span>
      <Button variant="icon" onclick={onClose}>
        <Icon name="close" label={t("close")} />
      </Button>
    </div>

    <div class="dialog-body">
      <!-- Install Directory Section -->
      <div class="settings-form-row settings-form-section">
        <span class="form-lbl">{t("install_folder_existing_game_path")}</span>
        <div class="path-with-buttons">
          <input
            type="text"
            class="settings-text-input"
            bind:value={config.install_path}
            placeholder={t("default_local_share_dmmgp_native", { id: game.product_id })}
          />
          <Button variant="secondary" onclick={onBrowseInstallDir}>
            {t("browse")}
          </Button>
          <Button
            variant="flat"
            onclick={() => (config.install_path = null)}
            disabled={!config.install_path}
            title={t("reset_to_default")}
          >
            {t("reset")}
          </Button>
        </div>
        <p class="form-hint">{t("pick_an_existing_install_folder")}</p>
        <div class="winetricks-buttons-row" style="margin-top: 4px;">
          <Button variant="accent" disabled={gameVerifyBusy} onclick={onVerifyFiles}>
            {gameVerifyBusy ? t("verifying_game_files") : t("verify_game_files")}
          </Button>
          <Button variant="flat" onclick={() => void api.openGameFolder(game.product_id)}>
            {t("open_install_folder")}
          </Button>
          <Button
            variant="danger"
            disabled={stopGameBusy}
            onclick={() => void handleStopGame()}
          >
            {t("stop_game")}
          </Button>
        </div>
        {#if gameVerifyResult}
          <div class="verb-status-line">
            {t("verify_ok_count", { ok: gameVerifyResult.ok_files, total: gameVerifyResult.total_files })}
            {#if gameVerifyResult.missing_files.length > 0 || gameVerifyResult.size_mismatch_files.length > 0}
              {t("verify_issues_count", {
                missing: gameVerifyResult.missing_files.length,
                mismatch: gameVerifyResult.size_mismatch_files.length,
              })}
              <Button variant="accent" style="margin-left: 8px;" onclick={onRepairRedownload}>
                {t("repair_redownload")}
              </Button>
            {/if}
          </div>
        {:else if gameVerifyError}
          <div class="verb-status-line">{gameVerifyError}</div>
        {/if}
      </div>

      <!-- Prefix tools: only shown when this game has its own dedicated prefix; otherwise managed in Program Settings -->
      <div class="settings-form-row settings-form-section">
        <span class="form-lbl">{t("wine_environment_tools")}</span>
        {#if config.wine_prefix?.trim()}
          <PrefixTools
            d3dStatus={gameD3dStatus}
            busy={gamePrefixBusy}
            statusMessage={gamePrefixStatus}
            {onOpenWinetricksGui}
            onInstallVerb={onInstallWinetricksVerb}
            onInstallWebview2={async () => {
              if (gamePrefixBusy) return;
              gamePrefixBusy = true;
              gamePrefixStatus = t("installing", { name: "WebView2" });
              try {
                const out = await api.installWebview2(game.product_id);
                gamePrefixStatus = t("done", { message: out.slice(0, 80) });
              } catch (e) {
                gamePrefixStatus = t("error", { message: formatApiError(e) });
              } finally {
                gamePrefixBusy = false;
              }
            }}
            onOpenPrefixFolder={() => void api.openPrefixFolder(game.product_id)}
            {onResetPrefix}
            {onBackupSavedata}
            onOpenBackupsFolder={() => void api.openSavedataBackupsFolder(game.product_id)}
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
              targetPrefix: gameD3dStatus ? t("target_prefix", { path: gameD3dStatus.prefix }) : "",
            }}
          />
        {:else}
          <p class="form-hint">
            {t("using_shared_prefix_hint")}
          </p>
          <div class="winetricks-buttons-row">
            <Button variant="accent" onclick={onCreateDedicatedPrefix}>
              {t("create_dedicated_prefix")}
            </Button>
            <Button variant="flat" onclick={() => void api.openPrefixFolder(game.product_id)}>
              {t("open_prefix_folder")}
            </Button>
            <Button variant="flat" disabled={gamePrefixBusy} onclick={onBackupSavedata}>
              {t("backup_savedata")}
            </Button>
          </div>
          {#if gamePrefixStatus}
            <div class="verb-status-line">{gamePrefixStatus}</div>
          {/if}
        {/if}
        <div class="path-with-buttons" style="margin-top: 8px;">
          <input
            type="text"
            class="settings-text-input"
            bind:value={runFilePath}
            placeholder={t("run_file_placeholder")}
          />
          <Button variant="secondary" onclick={() => void handlePickPrefixFile()}>
            {t("browse_file")}
          </Button>
          <Button
            variant="flat"
            disabled={runFileBusy || !runFilePath.trim()}
            onclick={() => void handleRunFileInPrefix()}
          >
            {t("run_file_in_prefix")}
          </Button>
        </div>
        <div class="winetricks-buttons-row" style="margin-top: 6px;">
          <Button
            variant="flat"
            size="sm"
            disabled={savedataRestoreBusy}
            onclick={() => void handleLoadSavedataBackups()}
          >
            {t("restore_savedata")}
          </Button>
        </div>
        {#if savedataBackups && savedataBackups.length > 0}
          <div class="env-table" style="margin-top: 6px;">
            {#each savedataBackups as backup (backup.filename)}
              <div class="env-row">
                <span class="env-key">{backup.filename}</span>
                <Button
                  variant="secondary"
                  size="sm"
                  disabled={savedataRestoreBusy}
                  onclick={() => void handleRestoreSavedata(backup.filename)}
                >
                  {t("restore_savedata")}
                </Button>
              </div>
            {/each}
          </div>
        {/if}
      </div>

      <!-- Shortcuts: the freedesktop entries can be re-created at any time -->
      <div class="settings-form-row settings-form-section">
        <span class="form-lbl">{t("shortcuts")}</span>
        <div class="shortcut-actions">
          <Button
            variant="accent"
            onclick={() => onAddShortcut("menu")}
            disabled={shortcutBusy || !gameShortcutState}
          >
            {gameShortcutState?.in_menu
              ? t("re_register_in_application_menu")
              : t("add_to_application_menu")}
          </Button>
          <Button
            variant="accent"
            onclick={() => onAddShortcut("desktop")}
            disabled={shortcutBusy || !gameShortcutState?.desktop_dir}
            title={gameShortcutState?.desktop_path ?? undefined}
          >
            {gameShortcutState?.on_desktop ? t("re_create_on_desktop") : t("add_to_desktop")}
          </Button>
          <Button
            variant="secondary"
            onclick={() => void handleExportSteamShortcut()}
            disabled={steamExportBusy}
          >
            {t("export_to_steam")}
          </Button>
        </div>
        {#if steamExportStatus}
          <div class="verb-status-line" style="margin-top: 6px;">{steamExportStatus}</div>
        {/if}
        <p class="form-hint">
          {#if gameShortcutState && !gameShortcutState.desktop_dir}
            {t("no_desktop_folder_so_only")}
          {:else if gameShortcutState}
            {gameShortcutState.in_menu ? t("in_the_app_menu") : t("not_in_the_app_menu")} ・
            {gameShortcutState.on_desktop ? t("on_the_desktop") : t("not_on_the_desktop")}
          {:else}
            {t("launch_the_game_straight_from_2")}
          {/if}
        </p>
      </div>

      <!-- Per-game overrides of global Game settings (collapsed unless customized) -->
      <details class="game-overrides-details" open={hasOverrides}>
        <summary class="game-overrides-summary">
          <span>{t("custom_runner_launch_overrides")}</span>
          <span class="game-overrides-badge" class:active={hasOverrides}>
            {hasOverrides ? t("customized_badge") : t("using_global_defaults_badge")}
          </span>
        </summary>
        <div class="game-overrides-body">
          {#if hasOverrides}
            <div class="game-overrides-reset-row">
              <Button
                variant="flat"
                size="sm"
                onclick={() => {
                  config.runner_path = null;
                  config.wine_prefix = null;
                  config.discrete_gpu = false;
                  config.performance_options = null;
                  config.custom_wrapper = "";
                  config.extra_env = {};
                }}
              >
                {t("reset_all_overrides")}
              </Button>
            </div>
          {/if}

          <!-- Runner Selection -->
          <div class="settings-form-row settings-form-section">
            <label for="game-runner-select" class="form-lbl">{t("wine_proton_runner")}</label>
            <ThemedSelect
              id="game-runner-select"
              class="settings-select"
              options={[
                { value: "", label: t("use_global_default", { path: settings.selected_runner_path }) },
                ...runners.map((r) => ({ value: r.path, label: `${r.name} (${r.path})` })),
              ]}
              value={config.runner_path ?? ""}
              onChange={(value) => {
                config.runner_path = value || null;
              }}
            />
          </div>

          <!-- Wine Prefix -->
          <div class="settings-form-row settings-form-section">
            <span class="form-lbl">{t("wine_prefix_wineprefix")}</span>
            <div class="path-with-buttons">
              <input
                type="text"
                class="settings-text-input"
                bind:value={config.wine_prefix}
                placeholder={t("use_global_default", { path: settings.default_wine_prefix })}
              />
              <Button variant="secondary" onclick={onBrowseWinePrefix}>
                {t("browse")}
              </Button>
              <Button
                variant="flat"
                onclick={() => (config.wine_prefix = null)}
                disabled={!config.wine_prefix}
                title={t("reset_to_default")}
              >
                {t("reset")}
              </Button>
            </div>
            <p class="form-hint">{t("you_can_give_this_game")}</p>
          </div>

          <!-- Discrete GPU on hybrid systems -->
          <label class="settings-check">
            <input type="checkbox" bind:checked={config.discrete_gpu} />
            <span>{t("prefer_the_discrete_gpu")}</span>
          </label>
          <p class="form-hint">
            {t("on_nvidia_optimus_or_amd")}
          </p>

          <label class="settings-check">
            <input
              type="checkbox"
              checked={config.performance_options !== null && config.performance_options !== undefined}
              onchange={(event) => {
                config.performance_options = event.currentTarget.checked
                  ? { ...settings.performance_options }
                  : null;
              }}
            />
            <span>{t("override_performance_options")}</span>
          </label>
          <p class="form-hint">{t("performance_options_override_hint")}</p>
          <LaunchPerformanceOptions
            options={config.performance_options ?? settings.performance_options}
            disabled={config.performance_options == null}
            onChange={(options) => (config.performance_options = options)}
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

          <!-- Launch Wrapper (%command%) & Env Presets -->
          <EnvPresets
            wrapperId="game-wrapper-input"
            wrapper={config.custom_wrapper ?? ""}
            extraEnv={config.extra_env}
            onChangeWrapper={(next) => {
              config.custom_wrapper = next;
            }}
            onToggleEnvPreset={(vars, active) => onToggleEnvPreset(config.extra_env, vars, active)}
            wrapperLabel={t("launch_command_wrapper_command")}
            wrapperPlaceholder={t("e_g_gamemoderun_command")}
            presetsLabel={t("env_presets")}
            japaneseLocaleLabel={t("japanese_locale")}
            hidrawLabel={t("hidraw_controller")}
          />

          <!-- Extra Environment Variables -->
          <div class="settings-form-row settings-form-section">
            <span class="form-lbl">{t("environment_variables")}</span>
            <div class="env-table">
              {#each Object.entries(config.extra_env) as [k, v]}
                <div class="env-row">
                  <span class="env-key">{k}</span>
                  <span class="env-eq">=</span>
                  <span class="env-val">{v}</span>
                  <Button
                    variant="danger"
                    size="sm"
                    iconOnly
                    aria-label={t("remove")}
                    onclick={() => removeEnvVar(k)}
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
                  bind:value={newEnvKey}
                />
                <span class="env-eq">=</span>
                <input
                  type="text"
                  placeholder={t("value_e_g_fps")}
                  class="env-input"
                  bind:value={newEnvVal}
                />
                <Button variant="accent" size="sm" onclick={addEnvVar}>
                  {t("add")}
                </Button>
              </div>
            </div>
          </div>
        </div>
      </details>
    </div>

    <div class="dialog-footer">
      <Button variant="secondary" onclick={onClose}>
        {t("cancel_2")}
      </Button>
      <Button variant="primary" onclick={onSave}>
        {t("save")}
      </Button>
    </div>
  </div>
</div>

<style>
  .properties-dialog {
    height: auto;
    max-height: min(85vh, calc(100vh - 40px));
  }

  .shortcut-actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }

  .game-overrides-details {
    border: 1px solid var(--dmm-gray-border);
    border-radius: 6px;
    background: var(--dmm-surface-muted);
    padding: 8px 12px;
  }

  .game-overrides-summary {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    cursor: pointer;
    font-size: 12px;
    font-weight: 700;
    color: var(--dmm-text-main);
    list-style: none;
  }

  .game-overrides-badge {
    font-size: 11px;
    font-weight: 600;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--dmm-surface-sunken);
    color: var(--dmm-text-muted);
  }

  .game-overrides-badge.active {
    background: var(--dmm-info-bg);
    color: var(--dmm-info-text);
  }

  .game-overrides-body {
    display: flex;
    flex-direction: column;
    gap: 12px;
    margin-top: 12px;
    padding-top: 10px;
    border-top: 1px solid var(--dmm-gray-border);
  }

  .game-overrides-reset-row {
    display: flex;
    justify-content: flex-end;
  }
</style>
