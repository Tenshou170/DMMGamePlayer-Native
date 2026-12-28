<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { api, formatApiError } from "#lib/api.js";
  import { t } from "#lib/i18n.svelte";
  import { renderMarkdown } from "#lib/markdown.js";
  import { modalLayer, modalZ } from "#lib/modal-stack.svelte";
  import type {
    ProtonInstallProgress,
    ProtonRelease,
    ProtonReleaseChannel,
    ProtonSourceId,
    ProtonSourceInfo,
    RunnerInfo,
  } from "#lib/types.js";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import ThemedSelect from "./ThemedSelect.svelte";

  let {
    runners,
    onRunnersChanged,
    onClose,
  }: {
    runners: RunnerInfo[];
    onRunnersChanged: () => Promise<void>;
    onClose: () => void;
  } = $props();

  let sources = $state<ProtonSourceInfo[]>([]);
  let selectedSourceId = $state<ProtonSourceId>("proton-ge");
  let channel = $state<ProtonReleaseChannel>("stable");
  let releases = $state<ProtonRelease[]>([]);
  let loading = $state(false);
  let busyVersion = $state<string | null>(null);
  let statusMessage = $state("");
  let changelogRelease = $state<ProtonRelease | null>(null);
  let installProgress = $state<ProtonInstallProgress | null>(null);
  let unlistenProgress: UnlistenFn | null = null;

  const SOURCE_SUBDIRS: Record<ProtonSourceId, string> = {
    "proton-ge": "proton/ge",
    "dw-proton": "proton/dwproton",
    "proton-cachyos": "proton/cachyos",
    "proton-cachyos-v3": "proton/cachyos-v3",
    "proton-wineland": "proton/wineland",
    "proton-wineland-v3": "proton/wineland-v3",
    "proton-wineland-wow64": "proton/wineland-wow64",
  };

  const selectedSource = $derived(
    sources.find((source) => source.id === selectedSourceId) ?? null
  );

  const changelogHtml = $derived(
    changelogRelease?.body ? renderMarkdown(changelogRelease.body) : ""
  );

  const progressPercent = $derived.by(() => {
    if (!installProgress || !installProgress.total_bytes || installProgress.total_bytes <= 0) {
      return null;
    }
    return Math.min(
      100,
      Math.round((installProgress.downloaded_bytes / installProgress.total_bytes) * 100)
    );
  });

  function formatMiB(bytes: number): string {
    return `${(bytes / (1024 * 1024)).toFixed(1)} MiB`;
  }

  function isInstalled(release: ProtonRelease): boolean {
    const subdir = SOURCE_SUBDIRS[release.source];
    const marker = `/${subdir}/${release.version}/proton`;
    return runners.some((runner) => runner.path.endsWith(marker));
  }

  onMount(() => {
    void listen<ProtonInstallProgress>("proton:download-progress", (event) => {
      installProgress = event.payload;
    })
      .then((unlisten) => {
        unlistenProgress = unlisten;
      })
      .catch(() => {});
    void api
      .listProtonSources()
      .then((list) => {
        sources = list;
        if (list.length > 0 && !list.some((s) => s.id === selectedSourceId)) {
          selectedSourceId = list[0].id;
        }
      })
      .catch((error) => {
        statusMessage = formatApiError(error);
      });
  });

  onDestroy(() => {
    unlistenProgress?.();
    unlistenProgress = null;
  });

  async function loadReleases() {
    loading = true;
    statusMessage = "";
    try {
      const targetChannel = selectedSource?.supports_preview_channel ? channel : undefined;
      releases = await api.listProtonReleases(selectedSourceId, targetChannel);
      if (releases.length === 0) {
        statusMessage = t("proton_no_releases_found");
      }
    } catch (error) {
      statusMessage = formatApiError(error);
      releases = [];
    } finally {
      loading = false;
    }
  }

  async function installRelease(release: ProtonRelease) {
    busyVersion = release.version;
    installProgress = {
      version: release.version,
      phase: "downloading",
      downloaded_bytes: 0,
      total_bytes: null,
    };
    statusMessage = t("proton_installing", { version: release.version });
    try {
      await api.installProtonRelease(release);
      await onRunnersChanged();
      statusMessage = t("proton_installed", { version: release.version });
    } catch (error) {
      statusMessage = formatApiError(error);
    } finally {
      busyVersion = null;
      installProgress = null;
    }
  }

  async function cancelInstall() {
    try {
      await api.cancelProtonInstall();
    } catch (error) {
      statusMessage = formatApiError(error);
    }
  }

  async function removeRelease(release: ProtonRelease) {
    busyVersion = release.version;
    statusMessage = "";
    try {
      await api.removeProtonRelease(release.source, release.version);
      await onRunnersChanged();
      statusMessage = t("proton_removed", { version: release.version });
    } catch (error) {
      statusMessage = formatApiError(error);
    } finally {
      busyVersion = null;
    }
  }

  function handleChangelogClick(event: MouseEvent) {
    const anchor = (event.target as HTMLElement | null)?.closest("a");
    if (!anchor) return;
    const href = anchor.getAttribute("href");
    if (!href || !(href.startsWith("https://") || href.startsWith("http://"))) return;
    event.preventDefault();
    void api.openExternalUrl(href);
  }
</script>

<div
  class="dmm-modal-backdrop"
  use:modalLayer={"proton-manager"}
  role="dialog"
  aria-modal="true"
  aria-label={t("proton_manager")}
  style="z-index: {modalZ('proton-manager')}"
>
  <div class="dmm-settings-dialog proton-manager-dialog">
    <div class="dialog-header">
      <span class="dialog-title">{t("proton_manager")}</span>
      <Button variant="icon" onclick={onClose}>
        <Icon name="close" label={t("close")} />
      </Button>
    </div>

    <div class="dialog-body proton-manager-body">
      <p class="form-hint">{t("proton_manager_hint")}</p>

      <div class="proton-manager-controls">
        <ThemedSelect
          id="proton-source-select"
          class="settings-select proton-source-select"
          options={sources.map((s) => ({ value: s.id, label: s.display_name }))}
          bind:value={selectedSourceId}
        />
        {#if selectedSource?.supports_preview_channel}
          <ThemedSelect
            id="proton-channel-select"
            class="settings-select proton-channel-select"
            options={[
              { value: "stable", label: t("proton_channel_stable") },
              { value: "preview", label: t("proton_channel_preview") },
            ]}
            bind:value={channel}
          />
        {/if}
        <Button
          variant="secondary"
          disabled={loading || sources.length === 0}
          onclick={() => void loadReleases()}
        >
          {loading ? t("loading") : t("proton_fetch_releases")}
        </Button>
      </div>

      {#if installProgress}
        <div class="proton-progress-box">
          <div class="proton-progress-header">
            <span class="proton-progress-label">
              {#if installProgress.phase === "verifying"}
                {t("proton_phase_verifying", { version: installProgress.version })}
              {:else if installProgress.phase === "extracting"}
                {t("proton_phase_extracting", { version: installProgress.version })}
              {:else}
                {t("proton_phase_downloading", { version: installProgress.version })}
              {/if}
            </span>
            {#if installProgress.phase === "downloading"}
              <span class="proton-progress-bytes">
                {formatMiB(installProgress.downloaded_bytes)}{#if installProgress.total_bytes}
                  / {formatMiB(installProgress.total_bytes)}
                {/if}{#if progressPercent !== null} ({progressPercent}%){/if}
              </span>
              <Button variant="danger" size="sm" onclick={() => void cancelInstall()}>
                {t("proton_cancel")}
              </Button>
            {/if}
          </div>
          <div class="proton-progress-track">
            <div
              class="proton-progress-fill"
              class:indeterminate={installProgress.phase !== "downloading" || progressPercent === null}
              style={
                installProgress.phase === "downloading" && progressPercent !== null
                  ? `width: ${progressPercent}%`
                  : undefined
              }
            ></div>
          </div>
        </div>
      {/if}

      {#if statusMessage}
        <div class="verb-status-line">{statusMessage}</div>
      {/if}

      {#if releases.length > 0}
        <div class="proton-release-list">
          {#each releases as release (`${release.source}:${release.version}`)}
            {@const installed = isInstalled(release)}
            {@const isBusy = busyVersion === release.version}
            <div class="proton-release-row">
              <div class="proton-release-meta">
                <span class="proton-release-version">{release.version}</span>
                {#if release.published_at}
                  <span class="proton-release-date">{release.published_at.slice(0, 10)}</span>
                {/if}
              </div>
              <div class="proton-release-actions">
                <Button
                  variant="flat"
                  size="sm"
                  onclick={() => (changelogRelease = release)}
                >
                  {t("proton_changelog")}
                </Button>
                {#if installed}
                  <Button
                    variant="danger"
                    size="sm"
                    disabled={busyVersion !== null}
                    onclick={() => void removeRelease(release)}
                  >
                    {isBusy ? t("loading") : t("proton_remove")}
                  </Button>
                {:else}
                  <Button
                    variant="accent"
                    size="sm"
                    disabled={busyVersion !== null}
                    onclick={() => void installRelease(release)}
                  >
                    {isBusy ? t("loading") : t("proton_install")}
                  </Button>
                {/if}
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <div class="dialog-footer">
      <Button variant="secondary" onclick={onClose}>
        {t("close")}
      </Button>
    </div>
  </div>
</div>

{#if changelogRelease}
  <div
    class="dmm-modal-backdrop"
    use:modalLayer={"proton-changelog"}
    role="dialog"
    aria-modal="true"
    aria-label="{changelogRelease.version} — {t('proton_changelog')}"
    style="z-index: {modalZ('proton-changelog')}"
  >
    <div class="dmm-settings-dialog proton-changelog-dialog">
      <div class="dialog-header">
        <span class="dialog-title">{changelogRelease.version} — {t("proton_changelog")}</span>
        <Button variant="icon" onclick={() => (changelogRelease = null)}>
          <Icon name="close" label={t("close")} />
        </Button>
      </div>

      <div class="dialog-body proton-changelog-body">
        {#if changelogRelease.published_at}
          <p class="form-hint">{changelogRelease.published_at.slice(0, 10)}</p>
        {/if}
        {#if changelogHtml}
          <div class="proton-changelog-content" role="presentation" onclick={handleChangelogClick}>
            {@html changelogHtml}
          </div>
        {:else}
          <p class="form-hint">{t("proton_changelog_empty")}</p>
        {/if}
      </div>

      <div class="dialog-footer">
        {#if changelogRelease.html_url}
          <Button
            variant="flat"
            onclick={() => void api.openExternalUrl(changelogRelease!.html_url!)}
          >
            {t("proton_open_release_page")}
          </Button>
        {/if}
        <Button variant="secondary" onclick={() => (changelogRelease = null)}>
          {t("close")}
        </Button>
      </div>
    </div>
  </div>
{/if}

<style>
  .proton-manager-dialog,
  .proton-changelog-dialog {
    height: auto;
    max-height: min(80vh, calc(100vh - 48px));
  }

  .proton-manager-body {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .proton-manager-controls {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }

  .proton-manager-controls :global(.proton-source-select) {
    flex: 1 1 200px;
    min-width: 0;
  }

  .proton-manager-controls :global(.proton-channel-select) {
    flex: 0 0 130px;
  }

  .proton-release-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 360px;
    overflow-y: auto;
    padding-right: 4px;
  }

  .proton-release-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 8px 10px;
    border: 1px solid var(--dmm-gray-border);
    border-radius: 6px;
    background: var(--dmm-surface);
  }

  .proton-release-meta {
    display: flex;
    align-items: baseline;
    gap: 8px;
    min-width: 0;
  }

  .proton-release-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .proton-release-version {
    font-size: 12px;
    font-weight: 600;
    color: var(--dmm-text-main);
  }

  .proton-release-date {
    font-size: 11px;
    color: var(--dmm-text-muted);
  }

  .proton-changelog-body {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .proton-changelog-content {
    font-size: 13px;
    line-height: 1.55;
    color: var(--dmm-text-main);
    word-break: break-word;
  }

  .proton-changelog-content :global(h1),
  .proton-changelog-content :global(h2),
  .proton-changelog-content :global(h3),
  .proton-changelog-content :global(h4) {
    margin: 14px 0 6px;
    font-size: 14px;
    font-weight: 700;
    color: var(--dmm-text-main);
  }

  .proton-changelog-content :global(h1) {
    font-size: 16px;
  }

  .proton-changelog-content :global(h2) {
    font-size: 15px;
  }

  .proton-changelog-content :global(p) {
    margin: 6px 0;
  }

  .proton-changelog-content :global(ul),
  .proton-changelog-content :global(ol) {
    margin: 6px 0;
    padding-left: 20px;
  }

  .proton-changelog-content :global(li) {
    margin: 3px 0;
  }

  .proton-changelog-content :global(code) {
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 12px;
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--dmm-surface-muted);
    border: 1px solid var(--dmm-gray-border);
  }

  .proton-changelog-content :global(pre) {
    margin: 8px 0;
    padding: 10px;
    border-radius: 6px;
    background: var(--dmm-surface-muted);
    border: 1px solid var(--dmm-gray-border);
    overflow-x: auto;
  }

  .proton-changelog-content :global(pre code) {
    padding: 0;
    border: none;
    background: transparent;
  }

  .proton-changelog-content :global(blockquote) {
    margin: 8px 0;
    padding: 4px 10px;
    border-left: 3px solid var(--dmm-gray-border);
    color: var(--dmm-text-muted);
  }

  .proton-changelog-content :global(a) {
    color: var(--dmm-blue);
    text-decoration: underline;
  }

  .proton-changelog-content :global(hr) {
    border: none;
    border-top: 1px solid var(--dmm-gray-border);
    margin: 12px 0;
  }

  .proton-progress-box {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    border: 1px solid var(--dmm-gray-border);
    border-radius: 6px;
    background: var(--dmm-surface);
  }

  .proton-progress-header {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
  }

  .proton-progress-label {
    flex: 1 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--dmm-text-main);
    font-weight: 600;
  }

  .proton-progress-bytes {
    font-size: 11px;
    color: var(--dmm-text-muted);
    white-space: nowrap;
  }

  .proton-progress-track {
    height: 6px;
    border-radius: 999px;
    background: var(--dmm-surface-muted);
    overflow: hidden;
  }

  .proton-progress-fill {
    height: 100%;
    background: var(--dmm-blue);
    transition: width 120ms linear;
  }

  .proton-progress-fill.indeterminate {
    width: 35%;
    animation: proton-indeterminate 1.2s ease-in-out infinite;
  }

  @keyframes proton-indeterminate {
    0% {
      transform: translateX(-100%);
    }
    100% {
      transform: translateX(300%);
    }
  }
</style>
