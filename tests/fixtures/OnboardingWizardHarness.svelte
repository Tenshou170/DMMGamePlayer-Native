<script lang="ts">
  import OnboardingWizard from "../../src/lib/components/OnboardingWizard.svelte";
  import { setLocale } from "../../src/lib/i18n.svelte";
  import type { RunnerSettings } from "../../src/lib/types.js";

  setLocale("en");
  let settings = $state<RunnerSettings>({
    selected_runner_path: "",
    default_wine_prefix: "",
    custom_wrapper: "",
    extra_env: {},
    performance_options: {
      gamemode: false,
      mangohud: false,
      gamescope: false,
      gamescope_width: 0,
      gamescope_height: 0,
      gamescope_fps: 0,
      gamescope_fullscreen: false,
      fps_limit: 0,
      hdr: false,
      wayland: false,
      wow64: false,
    },
    discord_rich_presence_enabled: false,
    use_umu: true,
    default_install_root: "",
    hide_window_after_launch: false,
    onboarding_complete: false,
    close_to_tray: true,
    start_hidden: false,
    autostart_enabled: false,
    default_page: "mygames",
    theme: "dark",
  });
</script>

<OnboardingWizard
  bind:settings
  runners={[]}
  adult={false}
  loggedIn={true}
  accountName="Test account"
  loginError=""
  onServiceChange={() => {}}
  onLogin={() => {}}
  onSubmitLogin={async () => true}
  onBrowseInstallRoot={() => {}}
  onFinish={() => {}}
  onSkip={() => {}}
/>

<style>
  :global(:root) {
    --dmm-action-bg: #c44806;
    --dmm-action-text: #ffffff;
    --dmm-border-strong: #d5d9dc;
    --dmm-surface-sunken: #f3f4f6;
    --dmm-text-muted: #6b7280;
  }
</style>
