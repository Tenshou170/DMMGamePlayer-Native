<script lang="ts">
  import type { PerformanceOptions } from "#lib/types.js";

  let {
    options,
    disabled = false,
    availability,
    onChange,
    labels,
  }: {
    options: PerformanceOptions;
    disabled?: boolean;
    availability?: {
      gamemode: boolean;
      mangohud: boolean;
      gamescope: boolean;
      wayland: boolean;
      wow64?: boolean;
    };
    onChange: (options: PerformanceOptions) => void;
    labels: {
      gamemode: string;
      mangohud: string;
      gamescope: string;
      gamescopeWidth: string;
      gamescopeHeight: string;
      gamescopeFps: string;
      gamescopeFullscreen: string;
      fpsLimit: string;
      hdr: string;
      wayland: string;
      wow64: string;
      notInstalled: string;
    };
  } = $props();

  function update<K extends keyof PerformanceOptions>(key: K, value: PerformanceOptions[K]) {
    onChange({ ...options, [key]: value });
  }

  function numberInputValue(event: Event): number {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    return Number.isFinite(value) && value > 0 ? Math.floor(value) : 0;
  }

  const gamemodeMissing = $derived(availability ? !availability.gamemode : false);
  const mangohudMissing = $derived(availability ? !availability.mangohud : false);
  const gamescopeMissing = $derived(availability ? !availability.gamescope : false);
  const waylandMissing = $derived(availability ? !availability.wayland : false);
  const wow64Missing = $derived(
    availability?.wow64 !== undefined ? !availability.wow64 : false
  );
</script>

<div class="performance-options">
  <div class="performance-toggles">
    <label class="settings-check">
      <input
        type="checkbox"
        checked={options.gamemode}
        disabled={disabled || (gamemodeMissing && !options.gamemode)}
        onchange={(event) => update("gamemode", event.currentTarget.checked)}
      />
      <span>{labels.gamemode}{#if gamemodeMissing} ({labels.notInstalled}){/if}</span>
    </label>
    <label class="settings-check">
      <input
        type="checkbox"
        checked={options.mangohud}
        disabled={disabled || (mangohudMissing && !options.mangohud)}
        onchange={(event) => update("mangohud", event.currentTarget.checked)}
      />
      <span>{labels.mangohud}{#if mangohudMissing} ({labels.notInstalled}){/if}</span>
    </label>
    <label class="settings-check">
      <input
        type="checkbox"
        checked={options.gamescope}
        disabled={disabled || (gamescopeMissing && !options.gamescope)}
        onchange={(event) => update("gamescope", event.currentTarget.checked)}
      />
      <span>{labels.gamescope}{#if gamescopeMissing} ({labels.notInstalled}){/if}</span>
    </label>
    <label class="settings-check">
      <input
        type="checkbox"
        checked={options.wayland}
        disabled={disabled || (waylandMissing && !options.wayland)}
        onchange={(event) => update("wayland", event.currentTarget.checked)}
      />
      <span>{labels.wayland}</span>
    </label>
    <label class="settings-check">
      <input
        type="checkbox"
        checked={options.hdr}
        disabled={disabled || (!options.gamescope && !options.wayland)}
        onchange={(event) => update("hdr", event.currentTarget.checked)}
      />
      <span>{labels.hdr}</span>
    </label>
    <label class="settings-check">
      <input
        type="checkbox"
        checked={options.wow64}
        disabled={disabled || (wow64Missing && !options.wow64)}
        onchange={(event) => update("wow64", event.currentTarget.checked)}
      />
      <span>{labels.wow64}{#if wow64Missing} ({labels.notInstalled}){/if}</span>
    </label>
  </div>

  <div class="performance-values">
    <label>
      <span>{labels.gamescopeWidth}</span>
      <input
        type="number"
        min="0"
        max="16384"
        step="1"
        value={options.gamescope_width || ""}
        disabled={disabled || !options.gamescope}
        oninput={(event) => update("gamescope_width", numberInputValue(event))}
      />
    </label>
    <label>
      <span>{labels.gamescopeHeight}</span>
      <input
        type="number"
        min="0"
        max="16384"
        step="1"
        value={options.gamescope_height || ""}
        disabled={disabled || !options.gamescope}
        oninput={(event) => update("gamescope_height", numberInputValue(event))}
      />
    </label>
    <label>
      <span>{labels.gamescopeFps}</span>
      <input
        type="number"
        min="0"
        max="1000"
        step="1"
        value={options.gamescope_fps || ""}
        disabled={disabled || !options.gamescope}
        oninput={(event) => update("gamescope_fps", numberInputValue(event))}
      />
    </label>
  </div>

  <label class="settings-check">
    <input
      type="checkbox"
      checked={options.gamescope_fullscreen}
      disabled={disabled || !options.gamescope}
      onchange={(event) => update("gamescope_fullscreen", event.currentTarget.checked)}
    />
    <span>{labels.gamescopeFullscreen}</span>
  </label>

  <label class="performance-fps">
    <span>{labels.fpsLimit}</span>
    <input
      type="number"
      min="0"
      max="1000"
      step="1"
      value={options.fps_limit || ""}
      disabled={disabled}
      oninput={(event) => update("fps_limit", numberInputValue(event))}
    />
  </label>
</div>

<style>
  .performance-options,
  .performance-toggles {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .performance-values {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
  }

  .performance-values label,
  .performance-fps {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
    color: var(--dmm-text-muted);
    font-size: 11px;
  }

  .performance-values input,
  .performance-fps input {
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-sm);
    padding: 6px 8px;
    color: var(--dmm-text);
    background: var(--dmm-surface);
  }
</style>
