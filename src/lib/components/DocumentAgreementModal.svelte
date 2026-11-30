<script lang="ts">
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { t } from "#lib/i18n.svelte";
  import { sanitizeHtml } from "#lib/html.js";
  import { modalLayer } from "#lib/modal-stack.svelte";
  import type { DocumentAgreementPrompt } from "#lib/types.js";

  let {
    zIndex,
    prompt,
    checkError,
    submitError,
    checking,
    submitting,
    accepted = $bindable(false),
    onAccept,
    onRetry,
    onContinue,
  }: {
    zIndex: number;
    prompt: DocumentAgreementPrompt | null;
    checkError: string | null;
    submitError: string | null;
    checking: boolean;
    submitting: boolean;
    accepted: boolean;
    onAccept: () => void;
    onRetry: () => void;
    onContinue: () => void;
  } = $props();
</script>

{#if prompt || checkError}
  <div
    class="agreement-backdrop"
    use:modalLayer={"documentAgreement"}
    role="dialog"
    aria-modal="true"
    style="z-index: {zIndex}"
  >
    <div class="agreement-dialog">
      <header class="agreement-header">
        <span class="agreement-heading">{t("terms_of_use")}</span>
        {#if !prompt}
          <Button variant="icon" onclick={onContinue}>
            <Icon name="close" label={t("close")} />
          </Button>
        {/if}
      </header>

      {#if prompt}
        <p class="agreement-intro">
          {prompt.profile_registration_required
            ? t("dmm_games_terms_registration_prompt")
            : t("dmm_games_terms_revised_prompt")}
        </p>
        <div class="agreement-content">
          {#if prompt.profile_registration_required && prompt.terms_of_use_html}
            <div class="agreement-html">{@html sanitizeHtml(prompt.terms_of_use_html)}</div>
          {:else}
            {#each prompt.documents as document (document.id)}
              <section class="agreement-document">
                <h2>{document.title}</h2>
                {#if document.description}
                  <p class="agreement-description">{document.description}</p>
                {/if}
                <div class="agreement-html">{@html sanitizeHtml(document.terms_html)}</div>
              </section>
            {/each}
          {/if}
        </div>
        {#if submitError}
          <p class="agreement-error" role="alert">{submitError}</p>
        {/if}
        <label class="agreement-check">
          <input type="checkbox" bind:checked={accepted} disabled={submitting} />
          <span>{t("i_agree_to_the_terms")}</span>
        </label>
        <footer class="agreement-footer">
          <Button
            variant="primary"
            size="lg"
            disabled={!accepted || submitting}
            onclick={onAccept}
          >
            {submitting ? t("loading_2") : t("accept_terms_and_continue")}
          </Button>
        </footer>
      {:else}
        <p class="agreement-error" role="alert">{checkError}</p>
        <footer class="agreement-footer">
          <Button variant="secondary" onclick={onContinue}>{t("continue_anyway")}</Button>
          <Button variant="primary" disabled={checking} onclick={onRetry}>
            {checking ? t("loading_2") : t("retry")}
          </Button>
        </footer>
      {/if}
    </div>
  </div>
{/if}

<style>
  .agreement-backdrop {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    padding: 20px;
    background: rgb(0 0 0 / 68%);
    backdrop-filter: blur(3px);
  }

  .agreement-dialog {
    display: flex;
    flex-direction: column;
    width: min(760px, 100%);
    max-height: min(82vh, 860px);
    overflow: hidden;
    border: 1px solid var(--dmm-gray-border);
    border-radius: 8px;
    background: var(--dmm-surface);
    color: var(--dmm-text-main);
    box-shadow: 0 18px 56px rgb(0 0 0 / 46%);
  }

  .agreement-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 52px;
    padding: 8px 14px 8px 20px;
    border-bottom: 1px solid var(--dmm-gray-border);
  }

  .agreement-heading {
    font-size: 15px;
    font-weight: 700;
  }

  .agreement-intro {
    margin: 16px 20px 10px;
    font-size: 13px;
    line-height: 1.5;
  }

  .agreement-content {
    min-height: 100px;
    margin: 0 20px;
    padding: 14px;
    overflow-y: auto;
    border: 1px solid var(--dmm-gray-border);
    border-radius: 5px;
    background: var(--dmm-surface-sunken);
    font-size: 12px;
    line-height: 1.6;
  }

  .agreement-document + .agreement-document {
    margin-top: 20px;
    padding-top: 18px;
    border-top: 1px solid var(--dmm-gray-border);
  }

  .agreement-document h2 {
    margin: 0 0 8px;
    font-size: 14px;
  }

  .agreement-description {
    color: var(--dmm-text-muted);
  }

  .agreement-html :global(h1),
  .agreement-html :global(h2),
  .agreement-html :global(h3) {
    margin: 12px 0 6px;
    font-size: 13px;
  }

  .agreement-html :global(p) {
    margin: 6px 0;
  }

  .agreement-html :global(a) {
    color: var(--dmm-orange-ink);
    overflow-wrap: anywhere;
  }

  .agreement-error {
    margin: 10px 20px 0;
    color: var(--dmm-danger-action);
    font-size: 12px;
  }

  .agreement-check {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 14px 20px;
    font-size: 13px;
  }

  .agreement-check input {
    accent-color: var(--dmm-orange-ink);
  }

  .agreement-footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 20px 18px;
  }

  @media (max-width: 600px) {
    .agreement-backdrop {
      padding: 10px;
    }

    .agreement-dialog {
      max-height: 90vh;
    }

    .agreement-content {
      margin-inline: 12px;
    }

    .agreement-intro,
    .agreement-check {
      margin-inline: 12px;
    }
  }
</style>
