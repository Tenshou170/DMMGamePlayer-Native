<script lang="ts">
  import Button from "./Button.svelte";

  const WRAPPER_PRESETS: [string, string][] = [
    ["mangohud", "MangoHud"],
    ["gamescope -W 1920 -H 1080 -f --", "Gamescope (1080p)"],
  ];

  let {
    wrapper,
    extraEnv,
    onChangeWrapper,
    onToggleEnvPreset,
    wrapperLabel,
    wrapperPlaceholder,
    presetsLabel = "Environment presets",
    japaneseLocaleLabel = "Japanese Locale",
    hidrawLabel = "HIDRAW Controller",
    wrapperId = "wrapper-input",
  }: {
    wrapper: string;
    extraEnv: Record<string, string>;
    onChangeWrapper: (next: string) => void;
    onToggleEnvPreset: (vars: Record<string, string>, active: boolean) => void;
    wrapperLabel: string;
    wrapperPlaceholder: string;
    presetsLabel?: string;
    japaneseLocaleLabel?: string;
    hidrawLabel?: string;
    wrapperId?: string;
  } = $props();

  const envPresets = $derived.by(() => {
    const list: { id: string; label: string; vars: Record<string, string> }[] = [
      { id: "wayland", label: "Wayland", vars: { PROTON_ENABLE_WAYLAND: "1" } },
      { id: "ja_locale", label: japaneseLocaleLabel, vars: { LC_ALL: "ja_JP.UTF-8", LANG: "ja_JP.UTF-8" } },
      {
        id: "fcitx",
        label: "IME (Fcitx5)",
        vars: { GTK_IM_MODULE: "fcitx", QT_IM_MODULE: "fcitx", XMODIFIERS: "@im=fcitx" },
      },
      { id: "hidraw", label: hidrawLabel, vars: { PROTON_ENABLE_HIDRAW: "1" } },
    ];
    return list;
  });

  function isPresetActive(vars: Record<string, string>): boolean {
    return Object.entries(vars).every(([k, v]) => extraEnv[k] === v);
  }

  function toggleWrapperToken(token: string) {
    const current = wrapper.trim();
    const base = current.replace(/%command%/g, "").trim();
    const has = base.includes(token);
    const nextBase = has
      ? base.replace(token, "").replace(/\s{2,}/g, " ").trim()
      : [base, token].filter(Boolean).join(" ").trim();
    onChangeWrapper(nextBase ? `${nextBase} %command%` : "");
  }
</script>

<div class="env-presets-block">
  <div class="settings-form-row">
    <label for={wrapperId} class="form-lbl">{wrapperLabel}</label>
    <div class="preset-row">
      {#each WRAPPER_PRESETS as [token, label] (token)}
        <Button
          variant="flat"
          size="sm"
          aria-pressed={wrapper.includes(token)}
          onclick={() => toggleWrapperToken(token)}
        >
          {label}
        </Button>
      {/each}
    </div>
    <input
      id={wrapperId}
      type="text"
      class="settings-text-input"
      value={wrapper}
      oninput={(e) => onChangeWrapper((e.currentTarget as HTMLInputElement).value)}
      placeholder={wrapperPlaceholder}
    />
  </div>

  <div class="settings-form-row">
    <span class="form-lbl">{presetsLabel}</span>
    <div class="preset-row">
      {#each envPresets as preset (preset.id)}
        {@const active = isPresetActive(preset.vars)}
        <Button
          variant="flat"
          size="sm"
          aria-pressed={active}
          onclick={() => onToggleEnvPreset(preset.vars, active)}
        >
          {preset.label}
        </Button>
      {/each}
    </div>
  </div>
</div>

<style>
  .env-presets-block {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .settings-form-row {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .form-lbl {
    font-size: 12px;
    font-weight: 700;
    color: var(--dmm-text-main);
  }

  .preset-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .settings-text-input {
    height: var(--dmm-control-h);
    padding: 0 10px;
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-control-radius);
    font-size: 12px;
    color: var(--dmm-text-main);
    background: var(--dmm-surface);
    box-sizing: border-box;
    width: 100%;
  }
</style>
