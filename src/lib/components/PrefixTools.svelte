<script lang="ts">
  import Button from "./Button.svelte";
  import type { D3dStatus } from "#lib/types.js";

  let {
    d3dStatus,
    busy = false,
    statusMessage = "",
    onOpenWinetricksGui,
    onInstallVerb,
    onInstallWebview2,
    onOpenPrefixFolder,
    onResetPrefix,
    onBackupSavedata,
    onOpenBackupsFolder,
    labels,
  }: {
    d3dStatus: D3dStatus | null;
    busy?: boolean;
    statusMessage?: string;
    onOpenWinetricksGui: () => void;
    onInstallVerb: (verb: string) => void;
    onInstallWebview2: () => void;
    onOpenPrefixFolder: () => void;
    onResetPrefix: () => void;
    onBackupSavedata?: () => void;
    onOpenBackupsFolder?: () => void;
    labels: {
      components: string;
      tools: string;
      cjkfonts: string;
      webview2: string;
      openWinetricksGui: string;
      recreatePrefix: string;
      openPrefixFolder: string;
      backupSavedata: string;
      openBackupsFolder: string;
      loading: string;
      protonManaged: string;
      dxvkApplied: string;
      dxvkNotInstalled: string;
      vkd3dApplied: string;
      vkd3dNotInstalled: string;
      targetPrefix: string;
    };
  } = $props();
</script>

<div class="prefix-tools-wrap">
  <div class="prefix-tools-group">
    <h4 class="prefix-tools-group-title">{labels.components}</h4>
    <div class="winetricks-buttons-row">
      <Button
        variant="secondary"
        size="sm"
        disabled={busy}
        onclick={() => onInstallVerb("cjkfonts")}
      >
        {labels.cjkfonts}
      </Button>
      <Button
        variant="secondary"
        size="sm"
        disabled={busy}
        onclick={() => onInstallVerb("fakejapanese")}
      >
        Fake Japanese
      </Button>
      <Button
        variant="secondary"
        size="sm"
        disabled={busy}
        onclick={() => onInstallVerb("vcrun2022")}
      >
        Visual C++ 2015-2022
      </Button>
      <Button
        variant="secondary"
        size="sm"
        disabled={busy}
        onclick={() => onInstallVerb("dotnet48")}
      >
        .NET Framework 4.8
      </Button>
      <Button
        variant="secondary"
        size="sm"
        disabled={busy}
        onclick={() => onInstallVerb("d3dx9")}
      >
        DirectX 9 (d3dx9)
      </Button>
      {#if !d3dStatus?.proton_managed}
        <Button
          variant="secondary"
          size="sm"
          disabled={busy}
          onclick={() => onInstallVerb("dxvk")}
        >
          DXVK (DirectX 9-11)
        </Button>
        <Button
          variant="secondary"
          size="sm"
          disabled={busy}
          onclick={() => onInstallVerb("vkd3d")}
        >
          VKD3D-Proton (DirectX 12)
        </Button>
      {/if}
      <Button
        variant="secondary"
        size="sm"
        disabled={busy}
        onclick={onInstallWebview2}
      >
        {labels.webview2}
      </Button>
    </div>
  </div>

  <div class="prefix-tools-group">
    <h4 class="prefix-tools-group-title">{labels.tools}</h4>
    <div class="winetricks-buttons-row">
      <Button
        variant="flat"
        size="sm"
        onclick={onOpenWinetricksGui}
      >
        {labels.openWinetricksGui}
      </Button>
      <Button
        variant="flat"
        size="sm"
        onclick={onOpenPrefixFolder}
      >
        {labels.openPrefixFolder}
      </Button>
      {#if onBackupSavedata}
        <Button
          variant="flat"
          size="sm"
          disabled={busy}
          onclick={onBackupSavedata}
        >
          {labels.backupSavedata}
        </Button>
      {/if}
      {#if onOpenBackupsFolder}
        <Button
          variant="flat"
          size="sm"
          onclick={onOpenBackupsFolder}
        >
          {labels.openBackupsFolder}
        </Button>
      {/if}
      <Button
        variant="danger"
        size="sm"
        disabled={busy}
        onclick={onResetPrefix}
      >
        {labels.recreatePrefix}
      </Button>
    </div>
  </div>

  {#if busy}
    <div class="prefix-progress-bar" aria-label={labels.loading}>
      <div class="prefix-progress-fill"></div>
    </div>
  {/if}

  {#if d3dStatus}
    <p class="form-hint">
      {#if d3dStatus.proton_managed}
        {labels.protonManaged}
      {:else}
        {d3dStatus.dxvk ? labels.dxvkApplied : labels.dxvkNotInstalled} ·
        {d3dStatus.vkd3d ? labels.vkd3dApplied : labels.vkd3dNotInstalled}
      {/if}
    </p>
    <p class="form-hint">{labels.targetPrefix}</p>
  {/if}

  {#if statusMessage}
    <div class="verb-status-line">{statusMessage}</div>
  {/if}
</div>

<style>
  .prefix-tools-wrap {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .prefix-tools-group {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
    padding: 12px;
    border: 1px solid var(--dmm-gray-border);
    border-radius: 6px;
    background: var(--dmm-surface);
  }

  .prefix-tools-group-title {
    margin: 0;
    color: var(--dmm-text-muted);
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .winetricks-buttons-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .prefix-progress-bar {
    position: relative;
    width: 100%;
    height: 4px;
    border-radius: 2px;
    background: var(--dmm-gray-border);
    overflow: hidden;
  }

  .prefix-progress-fill {
    position: absolute;
    inset: 0 auto 0 0;
    width: 38%;
    background: var(--dmm-blue);
    border-radius: 2px;
    animation: prefix-progress-slide 1.2s ease-in-out infinite;
  }

  @keyframes prefix-progress-slide {
    0% { transform: translateX(-100%); }
    100% { transform: translateX(300%); }
  }

  .form-hint {
    margin: 0;
    font-size: 11px;
    color: var(--dmm-text-muted);
    line-height: 1.45;
  }

  .verb-status-line {
    font-size: 11px;
    color: var(--dmm-text-main);
    background: var(--dmm-surface-muted);
    border: 1px solid var(--dmm-gray-border);
    border-radius: 4px;
    padding: 6px 8px;
    word-break: break-word;
  }
</style>
