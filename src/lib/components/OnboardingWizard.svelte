<script lang="ts">
  /**
   * First-launch setup. The order is deliberate: the account comes first and its Next button
   * stays disabled until a session exists, so the experience choices that follow (service,
   * theme, runtime, tray) are never made before the client knows whose library it is showing.
   * Everything it changes is written to the same `RunnerSettings` the 設定 dialog edits, so
   * there is no second source of truth.
   */
  import { locale, locales, setLocale, t, type Locale } from "#lib/i18n.svelte";
  import type { RunnerInfo, RunnerSettings } from "#lib/types.js";
  import Button from "./Button.svelte";
  import ThemedSelect from "./ThemedSelect.svelte";
  import { modalLayer, modalZ } from "#lib/modal-stack.svelte";

  let {
    settings = $bindable(),
    runners,
    adult,
    loggedIn,
    accountName,
    loginError,
    onServiceChange,
    onLogin,
    onSubmitLogin,
    onBrowseInstallRoot,
    onFinish,
    onSkip,
  }: {
    settings: RunnerSettings;
    runners: RunnerInfo[];
    adult: boolean;
    /** A session already exists: the wizard skips the sign-in block and unlocks Next. */
    loggedIn: boolean;
    /** Nickname, falling back to the e-mail/id so the greeting is never empty. */
    accountName: string;
    loginError: string;
    onServiceChange: (adult: boolean) => void;
    /** Fetch the sign-in URL and hand it to the desktop browser. */
    onLogin: () => void | Promise<void>;
    /** Redeem the pasted redirect URL / code; resolves false and sets `loginError` on failure. */
    onSubmitLogin: (code: string) => Promise<boolean>;
    onBrowseInstallRoot: () => void;
    onFinish: () => void;
    onSkip: () => void;
  } = $props();

  const LAST_STEP = 4;
  let step = $state(0);
  let authCode = $state("");
  let submitting = $state(false);

  /** FANZA may only be selected once the age note has been ticked. */
  let adultConfirmed = $state<boolean>(false);
  $effect(() => {
    // Already on FANZA (e.g. setup re-run): the note has effectively been accepted.
    if (adult) adultConfirmed = true;
  });

  function chooseService(targetAdult: boolean) {
    if (targetAdult && !adultConfirmed) return;
    onServiceChange(targetAdult);
  }

  function toggleAdultConfirmation() {
    adultConfirmed = !adultConfirmed;
    if (!adultConfirmed && adult) onServiceChange(false);
  }

  async function submitCode() {
    if (!authCode.trim() || submitting) return;
    submitting = true;
    try {
      const ok = await onSubmitLogin(authCode);
      if (ok) {
        authCode = "";
        step = 1;
      }
    } finally {
      submitting = false;
    }
  }

  /** Signing in is the gate: without a session the wizard stays on this step. */
  const canContinue = $derived(step !== 0 || loggedIn);
</script>

<div class="onboarding-backdrop" use:modalLayer={"onboarding"} style="z-index: {modalZ('onboarding')}">
  <div class="onboarding-dialog" role="dialog" aria-modal="true" aria-label={t("first_time_setup")}>
    <header class="onboarding-header">
      <span class="onboarding-title">{t("first_time_setup")}</span>
      <Button variant="link" size="sm" onclick={onSkip}>{t("later")}</Button>
    </header>

    <div class="onboarding-steps">
      {#each [
        t("setup_step_sign_in"),
        t("setup_step_appearance"),
        t("setup_step_runtime"),
        t("setup_step_downloads"),
        t("setup_step_startup"),
      ] as label, index}
        <span
          class="onboarding-step"
          class:active={index === step}
          class:done={index < step}
          aria-current={index === step ? "step" : undefined}
        >
          <span class="onboarding-step-index">{index + 1}</span>
          <span class="onboarding-step-label">{label}</span>
        </span>
      {/each}
    </div>

    <div class="onboarding-body">
      {#if step === 0}
        <h3 class="onboarding-heading">{t("welcome_to_dmmgameplayer_native")}</h3>
        <p class="onboarding-lead">{t("sign_in_first_to_load_your_library")}</p>

        <div class="onboarding-row">
          <label for="onboarding-language" class="onboarding-label">{t("display_language")}</label>
          <ThemedSelect
            id="onboarding-language"
            class="onboarding-select"
            options={locales.map((entry) => ({ value: entry.code, label: t(entry.label) }))}
            value={locale()}
            onChange={(value) => setLocale(value as Locale)}
          />
        </div>

        <div class="onboarding-login">
          <span class="onboarding-label">{t("sign_in_to_your_dmm_account")}</span>
          {#if loggedIn}
            <p class="onboarding-signed-in">{t("signed_in_as", { name: accountName })}</p>
          {:else}
            <p class="onboarding-hint">{t("complete_sign_in_in_the")}</p>
            <div class="onboarding-login-action">
              <Button variant="primary" fullWidth onclick={() => void onLogin()}>
                {t("open_the_login_page")}
              </Button>
            </div>
            <div class="onboarding-code-row">
              <input
                type="text"
                class="onboarding-input"
                placeholder={t("authorization_code_or_redirect_url")}
                bind:value={authCode}
                onkeydown={(e) => {
                  if (e.key === "Enter") void submitCode();
                }}
              />
              <Button
                variant="primary"
                disabled={!authCode.trim() || submitting}
                aria-busy={submitting}
                onclick={() => void submitCode()}
              >
                {submitting ? t("authenticating") : t("authenticate")}
              </Button>
            </div>
            {#if loginError}
              <p class="onboarding-error">{loginError}</p>
            {/if}
            <p class="onboarding-hint">{t("sign_in_required_to_continue")}</p>
          {/if}
        </div>
      {/if}

      {#if step === 1}
        <h3 class="onboarding-heading">{t("service")}</h3>
        <p class="onboarding-lead">{t("choose_which_service_the_store")}</p>

        <div class="onboarding-choices">
          <button
            type="button"
            class="onboarding-choice"
            class:active={!adult}
            onclick={() => chooseService(false)}
          >
            DMM GAMES
          </button>
          <button
            type="button"
            class="onboarding-choice"
            class:active={adult}
            disabled={!adultConfirmed}
            onclick={() => chooseService(true)}
          >
            FANZA GAMES
          </button>
        </div>

        <label class="onboarding-check age-note">
          <input type="checkbox" checked={adultConfirmed} onchange={toggleAdultConfirmation} />
          <span>{t("this_may_include_adult_content")}</span>
        </label>

        <div class="onboarding-row theme-row">
          <label for="onboarding-theme" class="onboarding-label">{t("theme")}</label>
          <ThemedSelect
            id="onboarding-theme"
            class="onboarding-select"
            options={[
              { value: "light", label: t("theme_light") },
              { value: "dark", label: t("theme_dark") },
              { value: "system", label: t("theme_system") },
            ]}
            bind:value={settings.theme}
          />
          <p class="onboarding-hint">{t("theme_hint")}</p>
        </div>
      {/if}

      {#if step === 2}
        <h3 class="onboarding-heading">{t("runtime")}</h3>
        <p class="onboarding-lead">{t("windows_games_run_through_wine")}</p>

        {#if runners.length > 0}
          <div class="onboarding-row">
            <label for="onboarding-runner" class="onboarding-label">{t("wine_proton_runner")}</label>
            <ThemedSelect
              id="onboarding-runner"
              class="onboarding-select"
              options={runners.map((runner) => ({ value: runner.path, label: runner.name }))}
              bind:value={settings.selected_runner_path}
            />
            <p class="onboarding-hint">{settings.selected_runner_path}</p>
          </div>

          <label class="onboarding-check">
            <input type="checkbox" bind:checked={settings.use_umu} />
            <span>{t("launch_proton_through_umu_recommended")}</span>
          </label>
        {:else}
          <p class="onboarding-warning">{t("no_wine_or_proton_installation")}</p>
        {/if}
      {/if}

      {#if step === 3}
        <h3 class="onboarding-heading">{t("download_options")}</h3>
        <p class="onboarding-lead">{t("choose_where_and_how_fast_to_download")}</p>

        <div class="onboarding-row">
          <label for="onboarding-install-root" class="onboarding-label">
            {t("default_install_location")}
          </label>
          <div class="path-with-buttons">
            <input
              id="onboarding-install-root"
              type="text"
              class="settings-text-input"
              bind:value={settings.default_install_root}
              placeholder="~/.local/share/dmmgp-native/games"
            />
            <Button variant="secondary" onclick={onBrowseInstallRoot}>
              {t("browse")}
            </Button>
          </div>
          <p class="onboarding-hint">{t("new_games_are_installed_into")}</p>
        </div>

        <div class="onboarding-row">
          <label for="onboarding-download-speed" class="onboarding-label">
            {t("download_speed_limit")}
          </label>
          <ThemedSelect
            id="onboarding-download-speed"
            class="onboarding-select"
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
            onChange={(value) => {
              settings.download_speed_limit_kbps = Number(value) || 0;
            }}
          />
          <p class="onboarding-hint">{t("download_speed_limit_hint")}</p>
        </div>
      {/if}

      {#if step === 4}
        <h3 class="onboarding-heading">{t("background_and_autostart")}</h3>
        <p class="onboarding-lead">{t("keeping_the_launcher_in_the")}</p>

        <div class="onboarding-background-options">
          <div class="onboarding-check-group">
            <label class="onboarding-check">
              <input type="checkbox" bind:checked={settings.close_to_tray} />
              <span>{t("keep_running_in_the_tray")}</span>
            </label>
            <p class="onboarding-hint">{t("quit_it_from_the_tray")}</p>
          </div>
          <label class="onboarding-check">
            <input type="checkbox" bind:checked={settings.autostart_enabled} />
            <span>{t("start_automatically_at_login")}</span>
          </label>
          <label class="onboarding-check">
            <input type="checkbox" bind:checked={settings.start_hidden} />
            <span>{t("start_in_the_tray")}</span>
          </label>
        </div>
      {/if}
    </div>

    <footer class="onboarding-footer">
      <Button
        variant="secondary"
        size="lg"
        style="min-width: 96px"
        disabled={step === 0}
        onclick={() => (step = Math.max(0, step - 1))}
      >
        {t("back")}
      </Button>
      {#if step < LAST_STEP}
        <Button
          variant="primary"
          size="lg"
          style="min-width: 96px"
          disabled={!canContinue}
          onclick={() => (step += 1)}
        >
          {t("next")}
        </Button>
      {:else}
        <Button variant="primary" size="lg" style="min-width: 96px" onclick={onFinish}>
          {t("get_started")}
        </Button>
      {/if}
    </footer>
  </div>
</div>

<style>
  .onboarding-backdrop {
    position: fixed;
    inset: 0;
    /* Layered by modalZ() from lib/modal-stack.svelte.ts. */
    background-color: var(--dmm-modal-backdrop);
    display: flex;
    align-items: center;
    justify-content: center;
    font-family: var(--dmm-font-sans);
  }

  .onboarding-dialog {
    width: 600px;
    max-width: calc(100vw - 32px);
    max-height: calc(100vh - 64px);
    display: flex;
    flex-direction: column;
    background-color: var(--dmm-surface);
    color: var(--dmm-text-main);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-dialog);
    box-shadow: var(--dmm-shadow-dialog);
    overflow: hidden;
  }

  .onboarding-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 16px;
    border-bottom: 1px solid var(--dmm-gray-border);
  }

  .onboarding-title {
    font-size: 14px;
    font-weight: 700;
  }

  .onboarding-steps {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 6px;
    padding: 10px 20px;
    background-color: var(--dmm-surface-muted);
    border-bottom: 1px solid var(--dmm-gray-border);
    font-size: 12px;
    color: var(--dmm-text-muted);
  }

  .onboarding-step {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    min-width: 0;
    line-height: 1.35;
    text-align: center;
  }

  .onboarding-step:not(:first-child)::before {
    content: "";
    position: absolute;
    z-index: 0;
    top: 9px;
    left: calc(-50% + 9px);
    right: calc(50% + 9px);
    height: 2px;
    border-radius: 2px;
    background-color: var(--dmm-border-strong);
  }

  .onboarding-step.done::before,
  .onboarding-step.active::before {
    background-color: var(--dmm-action-bg);
  }

  .onboarding-step-label {
    position: relative;
    z-index: 1;
    max-width: 100%;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .onboarding-step.active {
    color: var(--dmm-text-main);
    font-weight: 700;
  }

  .onboarding-step.done {
    color: var(--dmm-text-muted);
  }

  .onboarding-step.done .onboarding-step-index {
    background-color: var(--dmm-border-strong);
    color: var(--dmm-text-muted);
  }

  .onboarding-step-index {
    position: relative;
    z-index: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background-color: var(--dmm-surface-sunken);
    font-size: 11px;
  }

  .onboarding-step.active .onboarding-step-index {
    background-color: var(--dmm-action-bg);
    color: var(--dmm-action-text);
  }

  .onboarding-body {
    padding: 20px 22px;
    overflow-y: auto;
  }

  .onboarding-heading {
    margin: 0 0 8px;
    font-size: 16px;
  }

  .onboarding-lead {
    margin: 0 0 18px;
    font-size: 12px;
    line-height: 1.6;
    color: var(--dmm-text-muted);
  }

  .onboarding-row {
    margin-bottom: 18px;
  }

  .onboarding-label {
    display: block;
    margin-bottom: 6px;
    font-size: 12px;
    font-weight: 700;
    color: var(--dmm-text-main);
  }

  .onboarding-input {
    width: 100%;
    height: 32px;
    padding: 0 8px;
    border: 1px solid var(--dmm-gray-border);
    border-radius: 4px;
    font-size: 13px;
    background-color: var(--dmm-surface);
    color: var(--dmm-text-main);
  }

  /* Sign-in is the gate of the wizard, so it reads as its own panel rather than a form row. */
  .onboarding-login {
    padding: 12px;
    border: 1px solid var(--dmm-gray-border);
    border-radius: 6px;
    background-color: var(--dmm-surface-muted);
  }

  .onboarding-login-action {
    margin-top: 8px;
  }

  .onboarding-code-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px;
    margin-top: 10px;
  }

  .onboarding-signed-in {
    margin: 4px 0 0;
    padding: 8px 10px;
    border-radius: 4px;
    background-color: var(--dmm-success-bg);
    color: var(--dmm-success-text);
    font-size: 12px;
    font-weight: 700;
  }

  .onboarding-error {
    margin: 8px 0 0;
    color: var(--dmm-danger);
    font-size: 12px;
    line-height: 1.5;
  }

  .onboarding-choices {
    display: flex;
    gap: 8px;
  }

  .onboarding-choice {
    flex: 1 1 0;
    height: 34px;
    border: 1px solid var(--dmm-gray-border);
    border-radius: 4px;
    background-color: var(--dmm-surface);
    color: var(--dmm-text-main);
    font-size: 13px;
    cursor: pointer;
  }

  .onboarding-choice.active {
    border-color: var(--dmm-orange);
    color: var(--dmm-orange-ink);
    background-color: var(--dmm-warn-bg);
    font-weight: 700;
  }

  .onboarding-choice:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .age-note {
    margin: 10px 0 0;
  }

  .theme-row {
    margin-top: 18px;
    margin-bottom: 0;
  }

  .onboarding-hint {
    margin: 6px 0 0;
    font-size: 11px;
    line-height: 1.5;
    color: var(--dmm-text-muted);
    word-break: break-all;
  }

  .onboarding-warning {
    margin: 0;
    padding: 10px 12px;
    border-radius: 4px;
    background-color: var(--dmm-warn-bg);
    color: var(--dmm-warn-text);
    font-size: 12px;
    line-height: 1.6;
  }

  .onboarding-check {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    margin-bottom: 10px;
    font-size: 13px;
    line-height: 1.5;
    cursor: pointer;
  }

  .onboarding-check input {
    width: 14px;
    height: 14px;
    flex: 0 0 14px;
    margin: 2px 0 0;
  }

  .onboarding-background-options {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .onboarding-check-group .onboarding-check {
    margin-bottom: 0;
  }

  .onboarding-check-group .onboarding-hint {
    margin: 3px 0 0 22px;
  }

  .onboarding-footer {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    padding: 12px 16px;
    border-top: 1px solid var(--dmm-gray-border);
    background-color: var(--dmm-surface-muted);
  }

  @media (max-width: 560px) {
    .onboarding-steps {
      gap: 4px;
      padding-right: 12px;
      padding-left: 12px;
    }

    .onboarding-step {
      font-size: 11px;
    }
  }

</style>
