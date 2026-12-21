<script lang="ts">
  import type { PerformanceOptions } from "#lib/types.js";

  let {
    options,
    disabled = false,
    onChange,
    labels,
  }: {
    options: PerformanceOptions;
    disabled?: boolean;
    onChange: (options: PerformanceOptions) => void;
    labels: {
      gamemode: string;
      mangohud: string;
      gamescope: string;
      gamescopeWidth: string;
      gamescopeHeight: string;
      gamescopeFps: string;
      gamescopeFullscreen: string;
    };
  } = $props();

  function update<K extends keyof PerformanceOptions>(key: K, value: PerformanceOptions[K]) {
    onChange({ ...options, [key]: value });
  }

  function numberInputValue(event: Event): number {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    return Number.isFinite(value) && value > 0 ? Math.floor(value) : 0;
  }
</script>

<div class="performance-options">
  <div class="performance-toggles">
    <label class="settings-check">
      <input
        type="checkbox"
        checked={options.gamemode}
        disabled={disabled}
        onchange={(event) => update("gamemode", event.currentTarget.checked)}
      />
      <span>{labels.gamemode}</span>
    </label>
    <label class="settings-check">
      <input
        type="checkbox"
        checked={options.mangohud}
        disabled={disabled}
        onchange={(event) => update("mangohud", event.currentTarget.checked)}
      />
      <span>{labels.mangohud}</span>
    </label>
    <label class="settings-check">
      <input
        type="checkbox"
        checked={options.gamescope}
        disabled={disabled}
        onchange={(event) => update("gamescope", event.currentTarget.checked)}
      />
      <span>{labels.gamescope}</span>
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

  .performance-values label {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
    color: var(--dmm-text-muted);
    font-size: 11px;
  }

  .performance-values input {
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
