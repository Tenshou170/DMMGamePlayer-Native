<script lang="ts">
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { locale, t } from "#lib/i18n.svelte";
  import type { HomeGameItem, ProductDetail, ProductExtras, RelatedProduct } from "#lib/types.js";
  import { api } from "#lib/api.js";
  import { accessLabel, gameAccess, platformLabel } from "#lib/gameMeta.js";
  import { formatDmmComment, sanitizeHtml } from "#lib/html.js";
  import { modalLayer, modalZ } from "#lib/modal-stack.svelte";

  let {
    item,
    updateVersion = null,
    installed = false,
    onClose,
    onDownload,
    onPlay,
    onOpenStore,
    onOpenImage,
    onSelectProduct,
    onAction,
    onPurchase,
  }: {
    item: HomeGameItem | null;
    updateVersion?: string | null;
    installed?: boolean;
    onClose: () => void;
    onDownload: (item: HomeGameItem) => void;
    onPlay: (item: HomeGameItem) => void;
    onOpenStore: (item: HomeGameItem, url: string) => void;
    onOpenImage?: (url: string) => void;
    /** Shows another product in this same flyout instead of leaving the app. */
    onSelectProduct?: (item: HomeGameItem) => void;
    /** Runs the type-specific action (browser play / basket / install). */
    onAction?: (item: HomeGameItem) => void;
    /** Runs when the user clicks Buy on a paid title. */
    onPurchase?: (item: HomeGameItem) => void;
  } = $props();

  let detail = $state<ProductDetail | null>(null);
  let extras = $state<ProductExtras | null>(null);
  let recommendations = $state<HomeGameItem[]>([]);
  let related = $state<RelatedProduct[]>([]);
  let resolvedStoreUrl = $state<string | null>(null);
  let loading = $state(false);
  let error = $state<string | null>(null);
  let loadedFor = $state<string | null>(null);
  let galleryIndex = $state(0);
  let galleryEl = $state<HTMLDivElement | null>(null);
  let aboutExpanded = $state(false);
  let infoTab = $state<"spec" | "requirements">("spec");

  // ── Gallery auto-advance ───────────────────────────────────────────────────
  const GALLERY_INTERVAL_MS = 4000;
  let galleryTimer: ReturnType<typeof setInterval> | null = null;
  /** True while the pointer is inside the carousel or a control has focus. */
  let carouselHovered = $state(false);
  /** True right after the user manually picks a slide; suppresses the next auto-tick. */
  let userJustNavigated = false;

  function startGalleryTimer() {
    stopGalleryTimer();
    galleryTimer = setInterval(() => {
      // Don't advance over a video that is currently playing.
      if (galleryMedia[galleryIndex]?.kind === "video" && videoEl && !videoEl.paused) return;
      if (carouselHovered || userJustNavigated) {
        userJustNavigated = false;
        return;
      }
      if (galleryMedia.length > 1) {
        galleryIndex = (galleryIndex + 1) % galleryMedia.length;
      }
    }, GALLERY_INTERVAL_MS);
  }

  function stopGalleryTimer() {
    if (galleryTimer) {
      clearInterval(galleryTimer);
      galleryTimer = null;
    }
  }

  /** Restart the timer after user interaction so the next tick is a full interval away. */
  function resetGalleryTimer() {
    userJustNavigated = true;
    if (!carouselHovered) startGalleryTimer();
  }

  // Start/stop the timer when gallery content changes (new product loaded).
  $effect(() => {
    if (galleryMedia.length > 1) {
      startGalleryTimer();
    } else {
      stopGalleryTimer();
    }
    return () => stopGalleryTimer();
  });

  // Auto-scroll thumbnail strip to keep the active thumb visible.
  $effect(() => {
    void galleryIndex;
    galleryEl
      ?.querySelector(".gallery-thumb.active")
      ?.scrollIntoView({ behavior: "smooth", block: "nearest", inline: "center" });
  });

  type GalleryMedia = {
    kind: "video" | "image";
    src: string;
    thumb: string;
    webm?: string;
  };

  /** Full-size gallery entries: videos first, then images. */
  let galleryMedia = $derived<GalleryMedia[]>([
    ...(detail?.gallery_movies ?? [])
      .map((m) => ({
        kind: "video" as const,
        src: m.mp4_url ?? "",
        thumb: m.thumbnail_url ?? "",
        webm: m.webm_url ?? undefined,
      }))
      .filter((m) => Boolean(m.src)),
    ...(detail?.gallery_images ?? [])
      .map((image) => ({
        kind: "image" as const,
        src: image.image_url ?? image.thumbnail_url ?? "",
        thumb: image.thumbnail_url ?? image.image_url ?? "",
      }))
      .filter((m) => Boolean(m.src)),
  ]);

  let galleryLoadedSrc = $state<string | null>(null);
  const galleryImagePreloads = new Map<string, HTMLImageElement>();

  function preloadAdjacentGalleryImages(index: number) {
    if (galleryMedia.length < 2) return;
    for (const adjacentIndex of [
      (index - 1 + galleryMedia.length) % galleryMedia.length,
      (index + 1) % galleryMedia.length,
    ]) {
      const media = galleryMedia[adjacentIndex];
      if (media?.kind !== "image" || galleryImagePreloads.has(media.src)) continue;
      const preload = new Image();
      preload.decoding = "async";
      preload.src = media.src;
      galleryImagePreloads.set(media.src, preload);
    }
  }

  $effect(() => {
    preloadAdjacentGalleryImages(galleryIndex);
  });

  let activeMedia = $derived(galleryMedia[galleryIndex] ?? null);
  let gallery = $derived(galleryMedia.map((m) => m.src));

  let videoEl = $state<HTMLVideoElement | null>(null);

  function goToSlide(idx: number) {
    if (idx === galleryIndex) return;
    videoEl?.pause();
    galleryIndex = idx;
    resetGalleryTimer();
  }

  function stepGallery(delta: number) {
    if (gallery.length === 0) return;
    goToSlide((galleryIndex + delta + gallery.length) % gallery.length);
  }

  function onCarouselKeydown(event: KeyboardEvent) {
    if (event.key === "ArrowLeft") { event.preventDefault(); stepGallery(-1); }
    else if (event.key === "ArrowRight") { event.preventDefault(); stepGallery(1); }
  }

  // ── rest of component logic ────────────────────────────────────────────────

  function yen(value: number | null | undefined): string {
    if (value === null || value === undefined) return "—";
    return value === 0 ? t("free") : `¥${value.toLocaleString(locale())}`;
  }

  async function load(target: HomeGameItem) {
    if (loadedFor === target.product_id) return;
    loadedFor = target.product_id;
    loading = true;
    error = null;
    detail = null;
    galleryLoadedSrc = null;
    galleryImagePreloads.clear();
    extras = null;
    recommendations = [];
    related = [];
    resolvedStoreUrl =
      target.link_url && /^https?:\/\/games\.dmm\./i.test(target.link_url)
        ? target.link_url
        : null;
    try {
      const recommendRequest = api.getRecommendGames(
        target.is_adult ? "storeDetailAdult" : "storeDetailGeneral",
        6,
        target.is_adult,
        target.product_id,
      );
      if (gameAccess(target) === "browser") {
        recommendations = await recommendRequest.catch(() => []);
        return;
      }
      const webUrlRequest = resolvedStoreUrl
        ? Promise.resolve(resolvedStoreUrl)
        : api.resolveProductWebUrl(target.product_id, target.title, target.is_adult).catch(() => null);
      const [d, x, r, rel, webUrl] = await Promise.allSettled([
        api.getProductDetail(target.product_id, target.is_adult),
        api.getProductExtras(target.product_id, target.is_adult),
        recommendRequest,
        api.getRelatedProducts(target.product_id, target.is_adult),
        webUrlRequest,
      ]);
      if (webUrl.status === "fulfilled" && loadedFor === target.product_id) {
        resolvedStoreUrl = webUrl.value;
      }
      if (r.status === "fulfilled") recommendations = r.value;
      if (rel.status === "fulfilled") related = rel.value;
      if (d.status === "fulfilled") {
        detail = d.value;
        galleryIndex = 0;
        aboutExpanded = false;
        infoTab = "spec";
      } else {
        error = typeof d.reason === "string" ? d.reason : t("couldn_t_load_product_details");
      }
      if (x.status === "fulfilled") extras = x.value;
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    if (item) void load(item);
  });

  let dialogEl = $state<HTMLDivElement | null>(null);
  let lastProductId = $state<string | null>(null);
  $effect(() => {
    const pid = item?.product_id ?? null;
    if (pid === lastProductId) return;
    lastProductId = pid;
    if (dialogEl) dialogEl.scrollTop = 0;
  });

  let coverSrc = $derived(
    item?.image_url || gallery[0] || "/dmm-assets/images/games_logo.png"
  );

  let webOnly = $derived(item ? gameAccess(item) === "browser" : false);

  let access = $derived.by(() => {
    if (!item) return "free" as const;
    const bare = !item.floor && item.price == null && !item.platform_name;
    if (bare) {
      if (detail?.is_premium) return "premium" as const;
      if ((detail?.price ?? 0) > 0) return "paid" as const;
    }
    return gameAccess(item);
  });

  let button = $derived(extras?.button_info[0] ?? null);
  let mainButton = $derived(button?.main_button_info ?? null);
  let fileSize = $derived(button?.download_game_info?.file_size ?? null);

  let ctaLabel = $derived(
    access === "browser"
      ? t("play_in_browser")
      : access === "paid"
        ? t("buy")
        : mainButton?.is_free || mainButton?.is_display_get_for_free_label
          ? t("get_for_free")
          : mainButton?.actions?.includes("purchase")
            ? t("buy")
            : installed
              ? t("play_2")
              : t("downloads")
  );
  let ctaIsPurchase = $derived(
    access === "paid" ||
    (!(mainButton?.is_free || mainButton?.is_display_get_for_free_label) &&
      !!mainButton?.actions?.includes("purchase"))
  );

  let showStoreButton = $derived(
    !ctaIsPurchase && access !== "browser" && !!resolvedStoreUrl
  );

  function formatSize(bytes: number | null): string {
    if (!bytes) return "—";
    const gb = bytes / 1024 ** 3;
    if (gb >= 1) return `${gb.toFixed(1)} GB`;
    const mb = bytes / 1024 ** 2;
    return `${mb.toFixed(0)} MB`;
  }
</script>

{#if item}
  <div class="backdrop" use:modalLayer={"detail"} style="z-index: {modalZ('detail')}">
    <div class="dialog" bind:this={dialogEl}>
      <header>
        <span class="title">{t("product_details")}</span>
        <Button variant="icon" aria-label={t("close")} onclick={onClose}>
          <Icon name="close" />
        </Button>
      </header>

      <div class="body">
        <div class="cover">
          <img src={coverSrc} alt={detail?.title || item.title} />
          <span class="access-chip">{t(accessLabel(access))}</span>
          {#if item.discount_rate}
            <span class="discount">-{item.discount_rate}%</span>
          {/if}
        </div>

        <div class="info">
          <h2>{detail?.title || item.title}</h2>
          {#if item.maker}
            <div class="maker">{item.maker}</div>
          {/if}

          <div class="price">
            {yen(mainButton?.price ?? detail?.price ?? item.price)}
            {#if mainButton?.display_name?.includes("体験版")}
              <span class="detail-state-pill">{t("free_trial")}</span>
            {:else if mainButton?.display_name?.includes("予約") || mainButton?.game_state === "pre_order"}
              <span class="detail-state-pill">{t("pre_order")}</span>
            {/if}
          </div>

          {#if item.tags.length > 0}
            <div class="tags">
              {#each item.tags as tag}
                <span class="tag">{tag}</span>
              {/each}
            </div>
          {/if}

          <!--
            The store summary and `detail.content_text` carry the same description, so the
            summary is only a fallback: it shows for browser titles and failed detail loads,
            where there is no ゲーム紹介 section to render it.
          -->
          {#if item.comment && !detail && !loading}
            <div class="comment">{@html formatDmmComment(item.comment)}</div>
          {/if}

          <dl class="meta">
            <dt>{t("product_id")}</dt>
            <dd>{item.product_id}</dd>
            <dt>{t("platform")}</dt>
            <dd>
              {item.is_adult ? "FANZA GAMES" : "DMM GAMES"}{item.platform_name
                ? ` / ${t(platformLabel(item))}`
                : ""}
            </dd>
            {#if detail && detail.target_os_display.length > 0}
              <dt>{t("supported_os")}</dt>
              <dd>{detail.target_os_display.join(" / ")}</dd>
            {/if}
            {#if fileSize}
              <dt>{t("download_size")}</dt>
              <dd>{formatSize(fileSize)}</dd>
            {/if}
            {#if updateVersion}
              <dt>{t("latest_version")}</dt>
              <dd>{updateVersion}</dd>
            {/if}
            {#if !webOnly}
              <dt>{t("install_status")}</dt>
              <dd>{installed ? t("installed") : t("not_installed")}</dd>
            {/if}
          </dl>

          {#if webOnly}
            <p class="web-note">{t("browser_title_has_no_client")}</p>
          {/if}
        </div>
      </div>

      {#if loading}
        <p class="state">{t("loading_product")}</p>
      {:else if error}
        <p class="state error">{error}</p>
      {:else if detail}
        <div class="sections">
          {#if gallery.length > 0}
            <section>
              <h3>
                {t("gallery")}
                <span class="gallery-count">{galleryIndex + 1} / {gallery.length}</span>
              </h3>

              <!-- Carousel: the gallery stays inside the app instead of opening a browser tab. -->
              <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
              <div
                class="carousel"
                role="group"
                aria-label={t("gallery_images")}
                onkeydown={onCarouselKeydown}
                onmouseenter={() => { carouselHovered = true; stopGalleryTimer(); }}
                onmouseleave={() => { carouselHovered = false; startGalleryTimer(); }}
                onfocusin={() => { carouselHovered = true; stopGalleryTimer(); }}
                onfocusout={() => { carouselHovered = false; startGalleryTimer(); }}
              >
                {#if gallery.length > 1}
                  <button
                    type="button"
                    class="carousel-nav prev"
                    aria-label={t("previous_image")}
                    onclick={() => stepGallery(-1)}
                  >
                    ‹
                  </button>
                {/if}
                <div class="carousel-stage">
                  {#if activeMedia}
                    {#key activeMedia.src}
                    {#if activeMedia.kind === "video"}
                      <video
                        class="carousel-image video-media"
                        bind:this={videoEl}
                        poster={activeMedia.thumb || undefined}
                        controls
                        autoplay
                        muted
                        playsinline
                        onloadeddata={(event) => {
                          if (event.currentTarget === videoEl) galleryLoadedSrc = activeMedia.src;
                        }}
                        onplaying={() => (galleryLoadedSrc = activeMedia.src)}
                        onwaiting={(event) => {
                          if (event.currentTarget === videoEl) galleryLoadedSrc = null;
                        }}
                        onerror={(event) => {
                          if (event.currentTarget === videoEl) galleryLoadedSrc = activeMedia.src;
                        }}
                        onended={() => {
                          // Advance to the next slide when the video finishes naturally.
                          if (!carouselHovered) stepGallery(1);
                        }}
                      >
                        {#if activeMedia.webm}
                          <source src={activeMedia.webm} type="video/webm" />
                        {/if}
                        <source src={activeMedia.src} type="video/mp4" />
                      </video>
                    {:else}
                      <img
                        class="carousel-image"
                        class:media-ready={galleryLoadedSrc === activeMedia.src}
                        src={activeMedia.src}
                        alt=""
                        decoding="async"
                        fetchpriority="high"
                        onload={() => (galleryLoadedSrc = activeMedia.src)}
                        onerror={() => (galleryLoadedSrc = activeMedia.src)}
                      />
                    {/if}
                    {/key}
                    {#if galleryLoadedSrc !== activeMedia.src}
                      <span class="carousel-loading" aria-hidden="true"></span>
                    {/if}
                  {/if}
                </div>
                {#if gallery.length > 1}
                  <button
                    type="button"
                    class="carousel-nav next"
                    aria-label={t("next_image")}
                    onclick={() => stepGallery(1)}
                  >
                    ›
                  </button>
                {/if}
              </div>

              <div class="gallery" bind:this={galleryEl}>
                {#each galleryMedia as media, idx (`${media.src}_${idx}`)}
                  <button
                    type="button"
                    class="gallery-thumb"
                    class:active={idx === galleryIndex}
                    aria-label={t("show_image", { n: idx + 1 })}
                    onclick={() => goToSlide(idx)}
                  >
                    <img src={media.thumb || media.src} alt="" loading="lazy" />
                    {#if media.kind === "video"}
                      <span class="thumb-play" aria-hidden="true">▶</span>
                    {/if}
                  </button>
                {/each}
              </div>
            </section>
          {/if}

          {#if detail.content_text}
            <section>
              <h3>{t("about_the_game")}</h3>
              <div class="rich" class:about-clamp={!aboutExpanded} class:about-expanded={aboutExpanded}>
                {@html sanitizeHtml(detail.content_text)}
              </div>
              {#if detail.content_text.length > 100 || detail.content_text.includes("<br") || detail.content_text.includes("\n")}
                <button
                  type="button"
                  class="about-toggle"
                  onclick={() => (aboutExpanded = !aboutExpanded)}
                >
                  {aboutExpanded ? t("show_less") : t("show_more_2")}
                </button>
              {/if}
            </section>
          {/if}

          {#if detail.captions.length > 0}
            <section>
              <h3>{t("notes")}</h3>
              <ul class="captions">
                {#each detail.captions as caption, idx (idx)}
                  <li>{@html sanitizeHtml(caption)}</li>
                {/each}
              </ul>
            </section>
          {/if}

          {#if detail.link_tables.length > 0 || detail.specs.length > 0}
            <section>
              <div class="info-tabs" role="tablist">
                {#if detail.link_tables.length > 0}
                  <button
                    type="button"
                    role="tab"
                    class="info-tab"
                    class:active={infoTab === "spec" || detail.specs.length === 0}
                    aria-selected={infoTab === "spec" || detail.specs.length === 0}
                    onclick={() => (infoTab = "spec")}
                  >
                    {t("product_information")}
                  </button>
                {/if}
                {#if detail.specs.length > 0}
                  <button
                    type="button"
                    role="tab"
                    class="info-tab"
                    class:active={infoTab === "requirements" || detail.link_tables.length === 0}
                    aria-selected={infoTab === "requirements" || detail.link_tables.length === 0}
                    onclick={() => (infoTab = "requirements")}
                  >
                    {t("requirements")}
                  </button>
                {/if}
              </div>

              {#if (infoTab === "spec" || detail.specs.length === 0) && detail.link_tables.length > 0}
                <dl class="spec-table">
                  {#each detail.link_tables as table (table.disp_key)}
                    <dt>{table.disp_key}</dt>
                    <dd>
                      {table.disp_items.map((i) => i.disp_value).join(" / ")}
                    </dd>
                  {/each}
                </dl>
              {:else if detail.specs.length > 0}
                {#each detail.specs as spec, idx (idx)}
                  {#if spec.target_os}
                    <h4 class="os-head">{spec.target_os}</h4>
                  {/if}
                  {#if spec.spec_html}
                    <div class="rich spec">{@html sanitizeHtml(spec.spec_html)}</div>
                  {/if}
                {/each}
              {/if}
            </section>
          {/if}

          {#if extras?.dlc.is_dlc_exists}
            <section>
              <h3>{t("dlc_and_related_items")}</h3>
              <p class="dlc-line">
                {extras.dlc.is_dlc_purchased
                  ? t("you_own_downloadable_content_for")
                  : t("additional_content_is_available")}
              </p>
              {#if extras.dlc.dlc_page_url}
                <Button
                  variant="secondary"
                  onclick={() => extras?.dlc.dlc_page_url && onOpenImage?.(extras.dlc.dlc_page_url)}
                >
                  {t("view_list_2")}
                </Button>
              {/if}
            </section>
          {/if}

          {#if related.length > 0}
            <section>
              <h3>{t("other_versions")}</h3>
              <ul class="related-list">
                {#each related as alt, index (`${alt.url ?? alt.title}_${index}`)}
                  <li>
                    <button
                      type="button"
                      class="related-row"
                      disabled={!alt.url}
                      onclick={() => alt.url && onOpenImage?.(alt.url)}
                    >
                      <span class="related-title">{alt.title}</span>
                      {#if alt.is_free_to_play || alt.price != null}
                        <span class="related-price">
                          {alt.is_free_to_play ? t("free") : yen(alt.price)}
                        </span>
                      {/if}
                    </button>
                  </li>
                {/each}
              </ul>
            </section>
          {/if}

          {#if extras?.links.is_show_link_section && extras.links.link_list.length > 0}
            <section>
              <h3>{t("links")}</h3>
              <ul class="link-list">
                {#each extras.links.link_list as link (link.url)}
                  <li>
                    <button type="button" class="link-btn" onclick={() => onOpenImage?.(link.url)}>
                      {link.text} ↗
                    </button>
                  </li>
                {/each}
              </ul>
            </section>
          {/if}

          {#if item.qr_code_url}
            <section class="qr-callout">
              <img class="qr-img" src={item.qr_code_url} alt={t("mobile_play_supported")} loading="lazy" />
              <div class="qr-text">{t("mobile_play_supported")}</div>
            </section>
          {/if}

          {#if recommendations.length > 0}
            <section>
              <h3>{t("recommended")}</h3>
              <div class="rec-strip">
                {#each recommendations.slice(0, 5) as rec, index (`${rec.product_id}_${index}`)}
                  <button type="button" class="rec-card" onclick={() => onSelectProduct?.(rec)}>
                    <img src={rec.image_url ?? ""} alt={rec.title} loading="lazy" />
                    <span>{rec.title}</span>
                  </button>
                {/each}
              </div>
            </section>
          {/if}
        </div>
      {/if}

      <footer>
        {#if showStoreButton}
          <Button variant="secondary" onclick={() => resolvedStoreUrl && onOpenStore(item, resolvedStoreUrl)}>
            {t("open_in_store")}
          </Button>
        {/if}
        {#if installed}
          <Button variant="primary" onclick={() => onPlay(item)}>{t("play_2")}</Button>
        {:else if ctaIsPurchase}
          <Button variant="primary" onclick={() => (onPurchase ?? onAction)?.(item)}>
            {ctaLabel} ↗
          </Button>
        {:else if access === "browser"}
          <Button variant="primary" onclick={() => onAction?.(item)}>
            {ctaLabel} ↗
          </Button>
        {:else}
          <Button variant="primary" onclick={() => onDownload(item)}>
            {ctaLabel}
          </Button>
        {/if}
      </footer>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: var(--dmm-modal-backdrop);
    display: flex;
    align-items: center;
    justify-content: center;
    /* Layered by modalZ() from lib/modal-stack.svelte.ts. */
  }
  .dialog {
    width: min(780px, 92vw);
    max-height: 88vh;
    overflow: auto;
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-dialog);
    box-shadow: var(--dmm-shadow-dialog);
    color: var(--dmm-text-main);
  }
  header {
    position: sticky;
    top: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 16px;
    background: var(--dmm-surface);
    border-bottom: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-dialog) var(--dmm-radius-dialog) 0 0;
  }
  .title {
    font-size: 14px;
    font-weight: 700;
  }
  .body {
    display: flex;
    gap: 20px;
    padding: 16px;
  }
  .cover {
    position: relative;
    flex: 0 0 240px;
  }
  .cover img {
    width: 100%;
    border-radius: 6px;
    display: block;
  }
  .web-note {
    margin: 10px 0 0;
    font-size: 12px;
    line-height: 1.5;
    color: var(--dmm-text-muted);
  }
  .access-chip {
    position: absolute;
    bottom: 8px;
    left: 8px;
    background: rgba(0, 0, 0, 0.65);
    color: #fff;
    font-size: 11px;
    font-weight: 700;
    padding: 2px 7px;
    border-radius: 3px;
  }
  .discount {
    position: absolute;
    top: 8px;
    left: 8px;
    background: var(--dmm-action-bg);
    color: var(--dmm-action-text);
    font-size: 12px;
    font-weight: 700;
    padding: 2px 6px;
    border-radius: 3px;
  }
  .info {
    flex: 1;
    min-width: 0;
  }
  h2 {
    font-size: 18px;
    margin: 0 0 6px;
    line-height: 1.4;
  }
  .maker {
    font-size: 12px;
    color: var(--dmm-text-muted);
    margin-bottom: 8px;
  }
  .price {
    font-size: 20px;
    font-weight: 700;
    color: var(--dmm-orange-ink);
    margin-bottom: 10px;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .detail-state-pill {
    font-size: 11px;
    font-weight: 600;
    padding: 2px 8px;
    border-radius: 3px;
    background: var(--dmm-orange-soft, rgba(255, 102, 0, 0.14));
    color: var(--dmm-orange-ink);
    border: 1px solid var(--dmm-orange);
  }
  .qr-callout {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-radius-card);
    background: var(--dmm-surface-sunken);
  }
  .qr-img {
    width: 64px;
    height: 64px;
    border-radius: 4px;
    background: #fff;
    padding: 2px;
  }
  .qr-text {
    font-size: 12px;
    font-weight: 600;
    color: var(--dmm-text-main);
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-bottom: 10px;
  }
  .tag {
    font-size: 11px;
    background: var(--dmm-surface-sunken);
    border-radius: 3px;
    padding: 2px 6px;
    color: var(--dmm-text-main);
  }
  .comment {
    font-size: 12px;
    line-height: 1.6;
    color: var(--dmm-text-main);
    margin: 0 0 12px;
    max-height: 7.5em;
    overflow: auto;
  }
  .meta {
    display: grid;
    grid-template-columns: 110px 1fr;
    gap: 4px 10px;
    font-size: 12px;
    margin: 0;
  }
  .meta dt {
    color: var(--dmm-text-muted);
  }
  .meta dd {
    margin: 0;
    color: var(--dmm-text-main);
    word-break: break-all;
  }
  .state {
    margin: 0;
    padding: 10px 16px;
    font-size: 12px;
    color: var(--dmm-text-muted);
    border-top: 1px solid var(--dmm-gray-border);
  }
  .state.error {
    color: var(--dmm-danger);
  }
  .sections {
    padding: 0 16px 8px;
    border-top: 1px solid var(--dmm-gray-border);
  }
  .sections section {
    padding: 12px 0;
    border-bottom: 1px solid var(--dmm-gray-border);
  }
  .sections section:last-child {
    border-bottom: none;
  }
  h3 {
    font-size: 13px;
    font-weight: 700;
    margin: 0 0 8px;
    padding-left: 8px;
    border-left: 3px solid var(--dmm-orange);
  }
  h4.os-head {
    font-size: 12px;
    margin: 10px 0 4px;
    color: var(--dmm-text-main);
  }
  .spec-table {
    display: grid;
    grid-template-columns: 130px 1fr;
    gap: 5px 10px;
    font-size: 12px;
    margin: 0;
  }
  .spec-table dt {
    color: var(--dmm-text-muted);
    font-weight: 500;
  }
  .spec-table dd {
    margin: 0;
    color: var(--dmm-text-main);
    word-break: break-word;
  }
  .rich {
    font-size: 12px;
    line-height: 1.7;
    color: var(--dmm-text-main);
    max-height: 16em;
    overflow: auto;
    word-break: break-word;
  }
  .rich.spec {
    max-height: none;
    background: var(--dmm-surface-muted);
    border-radius: 4px;
    padding: 8px 10px;
  }
  .rich :global(a) {
    color: var(--dmm-orange-ink);
  }
  .rich :global(br) {
    line-height: 2;
  }
  .dlc-line {
    margin: 0 0 8px;
    font-size: 12px;
    color: var(--dmm-text-muted);
  }
  .rec-strip {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
    gap: 8px;
  }
  .rec-card {
    border: none;
    background: none;
    padding: 0;
    cursor: pointer;
    text-align: left;
    font-size: 11px;
    color: var(--dmm-text-main);
  }
  .rec-card img {
    width: 100%;
    aspect-ratio: 1 / 1;
    object-fit: contain;
    background: var(--dmm-surface-sunken);
    border-radius: 4px;
    display: block;
    margin-bottom: 4px;
  }
  .rec-card span {
    display: -webkit-box;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .related-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .related-row {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    min-height: var(--dmm-control-h-sm);
    padding: 0 10px;
    background: var(--dmm-surface-muted);
    border: 1px solid var(--dmm-gray-border);
    border-radius: var(--dmm-control-radius);
    font-size: 12px;
    color: var(--dmm-text-main);
    text-align: left;
    cursor: pointer;
  }
  .related-row:hover:not(:disabled) {
    border-color: var(--dmm-orange);
  }
  .related-row:disabled {
    cursor: default;
    color: var(--dmm-text-muted);
  }
  .related-title {
    flex: 1;
    min-width: 0;
  }
  .related-price {
    flex: 0 0 auto;
    font-weight: 700;
    color: var(--dmm-orange-ink);
  }
  .link-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .link-btn {
    border: none;
    background: none;
    padding: 0;
    color: var(--dmm-orange-ink);
    font-size: 12px;
    cursor: pointer;
    text-align: left;
  }
  .link-btn:hover {
    text-decoration: underline;
  }
  .captions {
    margin: 0;
    padding-left: 18px;
    font-size: 11px;
    line-height: 1.7;
    color: var(--dmm-text-muted);
  }
  .gallery-count {
    margin-left: 6px;
    font-size: 11px;
    font-weight: 400;
    color: var(--dmm-text-muted);
  }
  .carousel {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    background: #0d0d0d;
    border-radius: 4px;
    margin-bottom: 8px;
    outline: none;
  }
  /* Arrow keys work while focus is on any control inside the carousel. */
  .carousel:focus-within {
    box-shadow: 0 0 0 2px var(--dmm-orange);
  }
  .carousel-stage {
    position: relative;
    width: 100%;
    height: clamp(160px, 40vh, 340px);
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
  }
  .carousel-image {
    position: absolute;
    inset: 0;
    display: block;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .carousel-image:not(.video-media) {
    opacity: 0;
    transition: opacity 180ms ease-out;
  }
  .carousel-image.media-ready {
    opacity: 1;
  }
  .carousel-loading {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: rgb(13 13 13 / 32%);
    pointer-events: none;
  }
  .carousel-loading::after {
    width: 22px;
    height: 22px;
    border: 2px solid rgb(255 255 255 / 35%);
    border-top-color: var(--dmm-orange);
    border-radius: 50%;
    content: "";
    animation: gallery-spinner 700ms linear infinite;
  }
  @keyframes gallery-spinner {
    to { transform: rotate(360deg); }
  }
  @media (prefers-reduced-motion: reduce) {
    .carousel-image:not(.video-media) { transition: none; }
    .carousel-loading::after { animation-duration: 1.4s; }
  }
  .carousel-nav {
    position: absolute;
    top: 50%;
    transform: translateY(-50%);
    width: var(--dmm-control-h-sm);
    height: var(--dmm-control-h-sm);
    border-radius: 50%;
    border: none;
    background: rgba(0, 0, 0, 0.55);
    color: #fff;
    font-size: 18px;
    line-height: 1;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .carousel-nav:hover {
    background: rgba(0, 0, 0, 0.75);
  }
  .carousel-nav.prev {
    left: 6px;
  }
  .carousel-nav.next {
    right: 6px;
  }
  .gallery {
    display: flex;
    gap: 6px;
    overflow-x: auto;
    scroll-behavior: smooth;
    padding-bottom: 4px;
  }
  .gallery-thumb.active {
    border-color: var(--dmm-orange);
    box-shadow: 0 0 0 1px var(--dmm-orange);
  }
  .gallery-thumb {
    position: relative;
    flex: 0 0 96px;
    height: 54px;
    padding: 0;
    border: 1px solid var(--dmm-gray-border);
    border-radius: 3px;
    background: var(--dmm-surface-sunken);
    overflow: hidden;
    cursor: pointer;
  }
  .gallery-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .thumb-play {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 18px;
    color: #fff;
    text-shadow: 0 1px 4px rgba(0,0,0,0.8);
    pointer-events: none;
  }

  .about-clamp {
    max-height: 140px;
    overflow: hidden;
    mask-image: linear-gradient(to bottom, #000 65%, transparent 100%);
  }

  .about-expanded {
    max-height: none;
    overflow: visible;
  }

  .about-toggle {
    display: block;
    width: 100%;
    margin-top: 6px;
    padding: 6px 0;
    background: none;
    border: none;
    border-top: 1px solid var(--dmm-gray-border);
    color: var(--dmm-text-muted);
    font-size: 12px;
    cursor: pointer;
    text-align: center;
  }

  .about-toggle:hover {
    color: var(--dmm-text-main);
  }

  .info-tabs {
    display: flex;
    gap: 16px;
    border-bottom: 1px solid var(--dmm-gray-border);
    margin-bottom: 10px;
  }

  .info-tab {
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
    padding: 6px 2px;
    font-size: 13px;
    font-weight: 600;
    color: var(--dmm-text-muted);
    cursor: pointer;
  }

  .info-tab.active {
    color: var(--dmm-text-main);
    border-bottom-color: var(--dmm-text-main);
  }
  footer {
    position: sticky;
    bottom: 0;
    z-index: 2;
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 16px;
    background: var(--dmm-surface);
    border-top: 1px solid var(--dmm-gray-border);
    border-radius: 0 0 8px 8px;
  }
</style>
