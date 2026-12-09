<script lang="ts">
  import Icon from "./Icon.svelte";
  import { t } from "#lib/i18n.svelte";
  import type { DownloadProgress } from "#lib/types.js";

  type DownloadTask = DownloadProgress & {
    queued?: boolean;
    failed?: boolean;
    completed?: boolean;
    game_type?: string;
  };

  interface Props {
    downloadTasks: DownloadTask[];
    downloadDockExpanded: boolean;
    downloadDockHeight: number;
    downloadQueueOpen: boolean;
    activeTab: string;
    coverFor: (productId: string) => string | null;
    formatBytes: (bytes: number) => string;
    etaLabel: (task: DownloadTask) => string | null;
    onRetryTask: (task: DownloadTask) => void;
    onLaunchFromTask: (task: DownloadTask) => void;
    onOpenFolderForTask: (task: DownloadTask) => void;
    onPrioritizeTask: (task: DownloadTask) => void;
    onTogglePauseTask: (task: DownloadTask) => void;
    onDismissTask: (task: DownloadTask) => void;
    onCancelTask: (task: DownloadTask) => void;
    onOpenDownloadList: () => void;
  }

  let {
    downloadTasks,
    downloadDockExpanded = $bindable(),
    downloadDockHeight = $bindable(),
    downloadQueueOpen = $bindable(),
    activeTab,
    coverFor,
    formatBytes,
    etaLabel,
    onRetryTask,
    onLaunchFromTask,
    onOpenFolderForTask,
    onPrioritizeTask,
    onTogglePauseTask,
    onDismissTask,
    onCancelTask,
    onOpenDownloadList,
  }: Props = $props();
</script>

<!-- One task row: the running download, a single waiting download, or a queue entry. -->
{#snippet downloadTaskRow(task: DownloadTask, order: number | null = null)}
  <div
    class="download-task"
    class:paused={task.is_paused}
    class:queued={task.queued}
    class:failed={task.failed}
    class:completed={task.completed}
  >
    {#if task.queued}
      {@const cover = coverFor(task.product_id)}
      <div class="queue-lead">
        {#if cover}
          <img src={cover} alt="" />
        {:else}
          <span class="queue-lead-fallback"><Icon name="download" /></span>
        {/if}
        <span class="queue-lead-order">{order ?? 1}</span>
      </div>
    {/if}
    <div class="download-bar-left">
      <div class="download-bar-title-row">
        <span class="download-bar-title">{task.title}</span>
        {#if task.completed}
          <span class="download-bar-filename">{t("done_2")}</span>
        {:else if task.current_file}
          <span class="download-bar-filename">{task.current_file}</span>
        {/if}
      </div>
      <div class="download-bar-stats-row">
        {#if task.failed}
          <span class="error-stat" title={task.error ?? ""}>
            {task.error ?? t("download_failed")}
          </span>
        {:else if task.queued}
          <span>{t("waiting_to_start")}</span>
        {:else if task.completed}
          <span class="size-stat">{formatBytes(task.total_bytes)}</span>
        {:else}
          <span class="speed-stat">
            {task.is_paused ? t("paused") : `${task.speed_mbps.toFixed(2)} MB/s`}
          </span>
          <span class="size-stat">
            {formatBytes(task.downloaded_bytes)} / {formatBytes(task.total_bytes)}
          </span>
          <span class="percent-stat">{task.percentage.toFixed(1)}%</span>
          {@const eta = etaLabel(task)}
          {#if eta}
            <span class="eta-stat">{t("left", { time: eta })}</span>
          {/if}
        {/if}
      </div>
    </div>

    <div class="download-bar-center">
      <!-- A waiting row has nothing to show yet: an empty track read as a stuck 0 %. -->
      {#if !task.queued}
        <div
          class="download-progress-track"
          role="progressbar"
          aria-label={t("download_progress_for", { title: task.title })}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(task.percentage)}
          aria-valuetext={`${Math.round(task.percentage)}%`}
        >
          <div
            class="download-progress-fill"
            class:paused={task.is_paused}
            class:failed={task.failed}
            style="width: {task.percentage}%;"
          ></div>
        </div>
      {/if}
    </div>

    <div class="download-bar-controls">
      {#if task.failed}
        <button
          type="button"
          class="download-ctrl-btn retry-btn"
          onclick={() => onRetryTask(task)}
          title={t("retry")}
        >
          <Icon name="refresh" /><span>{t("retry")}</span>
        </button>
      {:else if task.completed}
        <button
          type="button"
          class="download-ctrl-btn"
          onclick={() => onLaunchFromTask(task)}
          title={t("launch")}
        >
          <Icon name="play" /><span>{t("launch")}</span>
        </button>
        <button
          type="button"
          class="download-ctrl-btn"
          onclick={() => onOpenFolderForTask(task)}
          title={t("open_folder")}
        >
          <Icon name="folder" /><span>{t("open_folder")}</span>
        </button>
      {:else if task.queued}
        <button
          type="button"
          class="download-ctrl-btn"
          onclick={() => onPrioritizeTask(task)}
          title={t("start_now")}
        >
          <Icon name="play" /><span>{t("start_now")}</span>
        </button>
      {:else}
        <button
          type="button"
          class="download-ctrl-btn pause-resume-btn"
          onclick={() => onTogglePauseTask(task)}
          title={task.is_paused ? t("resume") : t("pause")}
        >
          {#if task.is_paused}
            <Icon name="play" /><span>{t("resume")}</span>
          {:else}
            <Icon name="pause" /><span>{t("pause")}</span>
          {/if}
        </button>
      {/if}
      {#if task.failed || task.completed}
        <button
          type="button"
          class="download-ctrl-btn cancel-btn"
          onclick={() => onDismissTask(task)}
          title={t("close")}
        >
          <Icon name="close" /><span>{t("close")}</span>
        </button>
      {:else}
        <button
          type="button"
          class="download-ctrl-btn cancel-btn"
          onclick={() => onCancelTask(task)}
          title={t("cancel_2")}
        >
          <Icon name="close" /><span>{t("cancel_2")}</span>
        </button>
      {/if}
    </div>
  </div>
{/snippet}

<!--
  Docked Download Manager. The active task always has a row; with a second task both rows are
  shown, and anything beyond that folds into a collapsible queue list. Outside マイゲーム the
  whole bar collapses to that one active row.
-->
{#if downloadTasks.length > 0}
  {@const activeTask = downloadTasks.find(
    (task) => !task.queued && !task.failed && !task.completed,
  ) ?? null}
  {@const terminalTasks = downloadTasks.filter((task) => task.failed || task.completed)}
  {@const waitingTasks = downloadTasks.filter((task) => task.queued)}
  {@const primaryTask = activeTask ?? terminalTasks[0] ?? waitingTasks[0]}
  {@const queuedRest = waitingTasks.filter((task) => task !== primaryTask)}
  {@const terminalRest = terminalTasks.filter((task) => task !== primaryTask)}
  <div
    class="docked-download-bar"
    class:compact={!downloadDockExpanded}
    class:slim={!downloadDockExpanded}
    bind:clientHeight={downloadDockHeight}
  >
    {#if !downloadDockExpanded}
      {@const cover = coverFor(primaryTask.product_id)}
      <div
        class="download-task compact"
        class:paused={primaryTask.is_paused}
        class:queued={primaryTask.queued}
        class:failed={primaryTask.failed}
        class:completed={primaryTask.completed}
      >
        <!-- The cover doubles as the "show me the details" trigger: it expands the dock to
             the full manager rows in place, instead of navigating away from the page. -->
        <button
          type="button"
          class="dock-cover"
          onclick={() => (downloadDockExpanded = true)}
          title={t("download_details")}
        >
          {#if cover}
            <img src={cover} alt="" />
          {:else}
            <span class="dock-cover-fallback"><Icon name="download" /></span>
          {/if}
          <span class="dock-cover-pct">
            {primaryTask.queued ? "…" : `${Math.round(primaryTask.percentage)}%`}
          </span>
        </button>
        <div class="download-bar-left">
          <div class="download-bar-title-row">
            <span class="download-bar-title">{primaryTask.title}</span>
            {#if downloadTasks.length > 1}
              <span class="download-count-pill">
                {t("more", { count: downloadTasks.length - 1 })}
              </span>
            {/if}
          </div>
          <div class="download-bar-stats-row">
            {#if primaryTask.failed}
              <span class="error-stat" title={primaryTask.error ?? ""}>
                {primaryTask.error ?? t("download_failed")}
              </span>
            {:else if primaryTask.queued}
              <span>{t("waiting")}</span>
            {:else if primaryTask.completed}
              <span class="size-stat">{t("done_2")} · {formatBytes(primaryTask.total_bytes)}</span>
            {:else}
              <span class="speed-stat">
                {primaryTask.is_paused ? t("paused") : `${primaryTask.speed_mbps.toFixed(2)} MB/s`}
              </span>
              <span class="size-stat">
                {formatBytes(primaryTask.downloaded_bytes)} / {formatBytes(primaryTask.total_bytes)}
              </span>
            {/if}
          </div>
        </div>

        <div class="download-bar-center">
          <div
            class="download-progress-track"
            role="progressbar"
            aria-label={t("download_progress_for", { title: primaryTask.title })}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={Math.round(primaryTask.percentage)}
            aria-valuetext={
              primaryTask.queued ? t("waiting") : `${Math.round(primaryTask.percentage)}%`
            }
          >
            <div
              class="download-progress-fill"
              class:paused={primaryTask.is_paused}
              class:failed={primaryTask.failed}
              style="width: {primaryTask.queued ? 0 : primaryTask.percentage}%;"
            ></div>
          </div>
        </div>

        <div class="download-bar-controls">
          {#if !primaryTask.failed && !primaryTask.completed}
            <button
              type="button"
              class="download-ctrl-btn"
              onclick={() => onTogglePauseTask(primaryTask)}
              title={primaryTask.is_paused ? t("resume") : t("pause")}
            >
              <Icon name={primaryTask.is_paused ? "play" : "pause"} />
              <span>{primaryTask.is_paused ? t("resume") : t("pause")}</span>
            </button>
          {/if}
          <button
            type="button"
            class="download-ctrl-btn"
            onclick={onOpenDownloadList}
            title={t("downloads")}
          >
            <Icon name="download" /><span>{t("downloads")}</span>
          </button>
          {#if primaryTask.failed || primaryTask.completed}
            <button
              type="button"
              class="download-ctrl-btn cancel-btn"
              onclick={() => onDismissTask(primaryTask)}
              title={t("close")}
            >
              <Icon name="close" /><span>{t("close")}</span>
            </button>
          {:else}
            <button
              type="button"
              class="download-ctrl-btn cancel-btn"
              onclick={() => onCancelTask(primaryTask)}
              title={t("cancel_2")}
            >
              <Icon name="close" /><span>{t("cancel_2")}</span>
            </button>
          {/if}
        </div>
      </div>
    {:else}
      {#if activeTab !== "mygames"}
        <div class="dock-expanded-head">
          <span class="dock-expanded-title">{t("downloads")}</span>
          <button
            type="button"
            class="dock-collapse-btn"
            onclick={() => (downloadDockExpanded = false)}
            title={t("collapse")}
          >
            <span class="dock-collapse-chevron"><Icon name="chevron-down" /></span>
            <span>{t("collapse")}</span>
          </button>
        </div>
      {/if}
      {@render downloadTaskRow(
        primaryTask,
        primaryTask.queued ? waitingTasks.indexOf(primaryTask) + 1 : null,
      )}
      {#if queuedRest.length === 1}
        {@render downloadTaskRow(queuedRest[0], waitingTasks.indexOf(queuedRest[0]) + 1)}
      {:else if queuedRest.length > 1}
        <button
          type="button"
          class="download-queue-toggle"
          class:open={downloadQueueOpen}
          aria-expanded={downloadQueueOpen}
          onclick={() => (downloadQueueOpen = !downloadQueueOpen)}
        >
          <span class="download-queue-chevron"><Icon name="chevron-down" /></span>
          <span>{t("queued_downloads", { count: queuedRest.length })}</span>
        </button>
        {#if downloadQueueOpen}
          {#each queuedRest as task (task.product_id)}
            {@render downloadTaskRow(task, waitingTasks.indexOf(task) + 1)}
          {/each}
        {/if}
      {/if}
      {#each terminalRest as task (task.product_id)}
        {@render downloadTaskRow(task)}
      {/each}
    {/if}
  </div>
{/if}

<style>
  .docked-download-bar {
    position: fixed;
    bottom: 0;
    left: 0;
    right: 0;
    background-color: var(--dmm-chrome-bg);
    color: var(--dmm-chrome-text);
    border-top: 1px solid var(--dmm-chrome-border);
    display: flex;
    flex-direction: column;
    max-height: 42vh;
    overflow-y: auto;
    z-index: 100;
    box-shadow: var(--dmm-shadow-dock);
  }

  .download-task {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 20px;
    padding: 8px 20px;
    min-height: 58px;
  }

  .download-task + .download-task,
  .download-queue-toggle + .download-task {
    border-top: 1px solid var(--dmm-chrome-border);
  }

  .download-task.queued {
    opacity: 0.72;
  }

  .queue-lead {
    position: relative;
    display: inline-flex;
    flex: 0 0 auto;
    margin-right: 10px;
  }

  .queue-lead img,
  .queue-lead-fallback {
    width: 30px;
    height: 30px;
    border-radius: 4px;
    object-fit: cover;
    background-color: var(--dmm-chrome-surface);
  }

  .queue-lead-fallback {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 1px solid var(--dmm-chrome-border-strong);
    color: var(--dmm-chrome-text-muted);
  }

  .queue-lead-order {
    position: absolute;
    right: -5px;
    bottom: -5px;
    min-width: 15px;
    height: 15px;
    padding: 0 3px;
    border-radius: 8px;
    background-color: var(--dmm-chrome-border-strong);
    color: var(--dmm-chrome-text);
    font-size: 9px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .download-task.compact {
    min-height: 46px;
    padding: 6px 20px;
  }

  .docked-download-bar.slim .download-task.compact {
    min-height: 42px;
    padding: 5px 20px;
    gap: 14px;
  }

  .docked-download-bar.slim .download-bar-left {
    flex-direction: row;
    align-items: center;
    gap: 10px;
    min-width: 0;
    max-width: none;
    flex: 0 1 auto;
  }

  .docked-download-bar.slim .download-bar-title {
    max-width: 24ch;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .docked-download-bar.slim .download-bar-stats-row {
    gap: 8px;
    white-space: nowrap;
  }

  .docked-download-bar.slim .download-bar-center {
    max-width: none;
    min-width: 80px;
  }

  .docked-download-bar.slim .download-progress-track {
    height: 6px;
  }

  .docked-download-bar.slim .download-ctrl-btn {
    height: var(--dmm-control-h-sm);
    gap: 4px;
    padding: 0 10px;
  }

  .dock-cover {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    flex: 0 0 auto;
    background: none;
    border: none;
    padding: 0;
    color: var(--dmm-chrome-text);
    cursor: pointer;
  }

  .dock-cover img,
  .dock-cover-fallback {
    width: 34px;
    height: 34px;
    border-radius: 4px;
    object-fit: cover;
    background-color: var(--dmm-chrome-surface);
  }

  .dock-cover-fallback {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 1px solid var(--dmm-chrome-border-strong);
    color: var(--dmm-chrome-text-muted);
  }

  .dock-cover-pct {
    font-size: 13px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  .dock-cover:hover .dock-cover-pct {
    color: var(--dmm-orange-ink);
  }

  .dock-expanded-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 4px 20px;
    border-bottom: 1px solid var(--dmm-chrome-border);
    background-color: var(--dmm-chrome-surface);
  }

  .dock-expanded-title {
    font-size: 11px;
    font-weight: 700;
    color: var(--dmm-chrome-text-muted);
  }

  .dock-collapse-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    background: none;
    border: none;
    color: var(--dmm-chrome-text-muted);
    font-size: 11px;
    font-weight: 700;
    cursor: pointer;
    padding: 2px 4px;
  }

  .dock-collapse-btn:hover {
    color: var(--dmm-chrome-text);
  }

  .dock-collapse-chevron {
    display: inline-flex;
    transform: rotate(180deg);
  }

  .download-task.failed,
  .download-task.completed {
    background-color: var(--dmm-chrome-surface);
  }

  .error-stat {
    color: var(--dmm-danger);
    max-width: 360px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .download-progress-fill.failed {
    background-color: var(--dmm-danger-action);
  }

  .download-ctrl-btn.retry-btn {
    border-color: var(--dmm-danger-action);
    background-color: var(--dmm-danger-action);
    color: var(--dmm-danger-action-text);
  }

  .download-ctrl-btn.retry-btn:hover {
    background-color: var(--dmm-danger-action-hover);
    border-color: var(--dmm-danger-action-hover);
  }

  .download-count-pill {
    font-size: 10px;
    font-weight: bold;
    color: var(--dmm-chrome-text-muted);
    background-color: var(--dmm-chrome-border);
    border-radius: 9px;
    padding: 1px 8px;
  }

  .download-queue-toggle {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 20px;
    border: none;
    border-top: 1px solid var(--dmm-chrome-border);
    background-color: var(--dmm-chrome-surface);
    color: var(--dmm-chrome-text-muted);
    font-size: 11px;
    font-weight: bold;
    text-align: left;
    cursor: pointer;
  }

  .download-queue-toggle:hover {
    background-color: var(--dmm-chrome-hover);
    color: var(--dmm-chrome-text);
  }

  .download-queue-chevron {
    display: inline-flex;
    transition: transform 0.15s ease;
  }

  .download-queue-toggle.open .download-queue-chevron {
    transform: rotate(180deg);
  }

  .eta-stat {
    color: var(--dmm-chrome-text-muted);
  }

  .download-bar-left {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 260px;
    max-width: 380px;
  }

  .download-bar-title-row {
    display: flex;
    align-items: center;
    gap: 8px;
    overflow: hidden;
  }

  .download-bar-title {
    font-size: 13px;
    font-weight: bold;
    white-space: nowrap;
    color: var(--dmm-chrome-text);
  }

  .download-bar-filename {
    font-size: 11px;
    color: var(--dmm-chrome-text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .download-bar-stats-row {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: 11px;
    color: var(--dmm-chrome-text-muted);
  }

  .speed-stat {
    color: var(--dmm-orange-ink);
    font-weight: bold;
  }

  .download-bar-center {
    flex: 1;
    display: flex;
    align-items: center;
    max-width: 600px;
  }

  .download-progress-track {
    width: 100%;
    height: 8px;
    background-color: var(--dmm-chrome-track);
    border-radius: 4px;
    overflow: hidden;
  }

  .download-progress-fill {
    height: 100%;
    background-color: var(--dmm-orange);
    border-radius: 4px;
    transition: width 0.2s ease;
  }

  .download-progress-fill.paused {
    background-color: var(--dmm-warn-text);
  }

  .download-bar-controls {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .download-ctrl-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: var(--dmm-control-h);
    border: 1px solid var(--dmm-chrome-border-strong);
    background-color: var(--dmm-chrome-surface);
    color: var(--dmm-chrome-text);
    border-radius: var(--dmm-control-radius);
    padding: 0 14px;
    font-size: 12px;
    font-weight: bold;
    cursor: pointer;
    transition: background-color 0.15s ease;
    white-space: nowrap;
  }

  .download-ctrl-btn:hover {
    background-color: var(--dmm-chrome-border-strong);
  }

  .download-ctrl-btn.cancel-btn {
    color: var(--dmm-danger);
  }

  .download-ctrl-btn.cancel-btn:hover {
    background-color: var(--dmm-danger-action-hover);
    border-color: var(--dmm-danger-action-hover);
    color: var(--dmm-danger-action-text);
  }
</style>
