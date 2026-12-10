<script lang="ts">
  import { t } from "#lib/i18n.svelte";
  import type { MissionRelatedApp } from "#lib/types.js";

  let {
    apps,
    onOpenLink,
  }: {
    apps: MissionRelatedApp[];
    onOpenLink: (url: string) => void;
  } = $props();
</script>

{#if apps.length}
  <section class="mission-related-apps" aria-label={t("mission_related_games")}>
    {#each apps as app (app.product_id ?? app.title)}
      {#if app.link}
        <a
          class="mission-related-app"
          href={app.link}
          target="_blank"
          rel="noreferrer"
          onclick={(event) => {
            event.preventDefault();
            if (app.link) onOpenLink(app.link);
          }}
        >
          {#if app.icon}
            <img src={app.icon} alt="" loading="lazy" />
          {/if}
          <span>{app.title}</span>
        </a>
      {:else}
        <div class="mission-related-app">
          {#if app.icon}
            <img src={app.icon} alt="" loading="lazy" />
          {/if}
          <span>{app.title}</span>
        </div>
      {/if}
    {/each}
  </section>
{/if}

<style>
  .mission-related-apps {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    min-width: 0;
  }

  .mission-related-app {
    display: flex;
    align-items: center;
    gap: 12px;
    width: min(280px, 100%);
    min-height: 84px;
    padding: 10px;
    color: var(--dmm-text-main);
    text-decoration: none;
    background: var(--dmm-surface-muted);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-card);
  }

  a.mission-related-app:hover {
    border-color: var(--dmm-orange);
  }

  .mission-related-app img {
    width: 64px;
    height: 64px;
    flex: none;
    object-fit: cover;
    border-radius: 6px;
    background: var(--dmm-surface-sunken);
  }

  .mission-related-app span {
    min-width: 0;
    font-size: 12px;
    line-height: 1.5;
    overflow-wrap: anywhere;
  }
</style>
