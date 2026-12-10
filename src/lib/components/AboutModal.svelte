<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import { isTauri } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { t } from "#lib/i18n.svelte";
  import { modalLayer, modalZ } from "#lib/modal-stack.svelte";
  import { APP_DISPLAY_NAME } from "#lib/window-title.js";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";

  const REPOSITORY_URL = "https://github.com/Tenshou170/DMMGamePlayer-Native";
  const LICENSE_URL = `${REPOSITORY_URL}/blob/main/LICENSE`;

  interface Props {
    dmmClientVersion: string;
    onClose: () => void;
    onOpenExternalUrl: (url: string) => void;
  }

  let { dmmClientVersion, onClose, onOpenExternalUrl }: Props = $props();
  let nativeVersion = $state<string | null>(null);
  let nativeVersionError = $state(false);
  let dialogElement = $state<HTMLDivElement | null>(null);

  onMount(() => {
    dialogElement?.querySelector<HTMLButtonElement>("button:not([disabled])")?.focus();
    if (!isTauri()) return;

    void getVersion()
      .then((version) => {
        nativeVersion = version;
      })
      .catch((error) => {
        console.error("Could not read the native application version:", error);
        nativeVersionError = true;
      });
  });
</script>

<div
  class="dmm-modal-backdrop about-backdrop"
  use:modalLayer={"about"}
  role="presentation"
  style="z-index: {modalZ('about')}"
>
  <div
    class="dmm-settings-dialog about-dialog"
    bind:this={dialogElement}
    role="dialog"
    aria-modal="true"
    aria-labelledby="about-title"
    aria-describedby="about-disclaimer"
    tabindex="-1"
    onkeydown={(event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        onClose();
      } else if (event.key === "Tab") {
        const buttons = dialogElement?.querySelectorAll<HTMLButtonElement>(
          "button:not([disabled])",
        );
        const first = buttons?.[0];
        const last = buttons?.[buttons.length - 1];
        if (!first || !last) {
          event.preventDefault();
        } else if (event.shiftKey && document.activeElement === first) {
          event.preventDefault();
          last.focus();
        } else if (!event.shiftKey && document.activeElement === last) {
          event.preventDefault();
          first.focus();
        }
      }
    }}
  >
    <div class="dialog-header">
      <h2 class="dialog-title" id="about-title">{t("about_dmm_games_player")}</h2>
      <Button variant="icon" onclick={onClose}>
        <Icon name="close" label={t("close")} />
      </Button>
    </div>

    <div class="dialog-body about-body">
      <div class="about-brand">
        <img src="/favicon.png" alt="" width="48" height="48" />
        <div>
          <strong>{APP_DISPLAY_NAME}</strong>
          <p>{t("about_community_description")}</p>
        </div>
      </div>

      <dl class="about-versions">
        <div>
          <dt>{t("native_app_version")}</dt>
          <dd>
            {#if nativeVersion}
              v{nativeVersion}
            {:else if nativeVersionError}
              {t("version_unavailable")}
            {:else if isTauri()}
              {t("loading")}
            {:else}
              {t("browser_preview")}
            {/if}
          </dd>
        </div>
        <div>
          <dt>{t("dmm_client_compatibility_version")}</dt>
          <dd>v{dmmClientVersion}</dd>
        </div>
      </dl>

      <p class="about-disclaimer" id="about-disclaimer">{t("about_unofficial_disclaimer")}</p>
      <div class="about-links">
        <Button variant="link" onclick={() => onOpenExternalUrl(REPOSITORY_URL)}>
          {t("project_source")}
        </Button>
        <Button variant="link" onclick={() => onOpenExternalUrl(LICENSE_URL)}>
          {t("mit_license")}
        </Button>
      </div>
    </div>

    <div class="dialog-footer">
      <Button variant="primary" onclick={onClose}>{t("close")}</Button>
    </div>
  </div>
</div>

<style>
  .about-backdrop {
    box-sizing: border-box;
  }

  .about-dialog {
    width: min(500px, calc(100vw - 40px));
    height: auto;
    max-height: calc(100vh - 40px);
  }

  .about-dialog .dialog-title {
    margin: 0;
  }

  .about-body {
    gap: 16px;
  }

  .about-brand {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 12px;
    border: 1px solid var(--dmm-gray-border);
    border-left: 3px solid var(--dmm-orange);
    border-radius: 6px;
    background: var(--dmm-surface-muted);
  }

  .about-brand img {
    flex: 0 0 auto;
    border-radius: 10px;
  }

  .about-brand strong {
    font-size: 15px;
  }

  .about-brand p,
  .about-disclaimer {
    margin: 4px 0 0;
    color: var(--dmm-text-muted);
    font-size: 12px;
    line-height: 1.55;
  }

  .about-versions {
    display: grid;
    gap: 8px;
    margin: 0;
    padding: 12px;
    border: 1px solid var(--dmm-gray-border);
    border-radius: 6px;
    background: var(--dmm-surface-muted);
  }

  .about-versions > div {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 4px 12px;
  }

  .about-versions dt {
    color: var(--dmm-text-muted);
  }

  .about-versions dd {
    margin: 0;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
  }

  .about-disclaimer {
    margin: 0;
  }

  .about-links {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
  }
</style>
