<script lang="ts">
  import Button from "./Button.svelte";
  import { t } from "#lib/i18n.svelte";
  import { modalLayer, modalZ } from "#lib/modal-stack.svelte";

  interface AppDialogRequest {
    kind: "alert" | "confirm";
    message: string;
  }

  interface Props {
    request: AppDialogRequest;
    dialogElement: HTMLElement | null;
    onClose: (result: boolean) => void;
  }

  let { request, dialogElement = $bindable(), onClose }: Props = $props();
</script>

<div
  class="dmm-modal-backdrop app-dialog-backdrop"
  use:modalLayer={"app-dialog"}
  role="presentation"
  style="z-index: {modalZ('app-dialog')}"
>
  <div
    class="dmm-settings-dialog app-dialog"
    bind:this={dialogElement}
    role="alertdialog"
    aria-modal="true"
    aria-labelledby="app-dialog-title"
    aria-describedby="app-dialog-message"
    tabindex="-1"
    onkeydown={(event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        onClose(false);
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
      <h2 class="dialog-title app-dialog-title" id="app-dialog-title">
        {t(request.kind === "confirm" ? "confirmation" : "notice")}
      </h2>
    </div>
    <div class="dialog-body app-dialog-body">
      <p class="app-dialog-message" id="app-dialog-message">{request.message}</p>
    </div>
    <div class="app-dialog-actions">
      {#if request.kind === "confirm"}
        <Button variant="secondary" onclick={() => onClose(false)}>
          {t("cancel_2")}
        </Button>
      {/if}
      <Button variant="primary" onclick={() => onClose(true)}>
        {t("ok")}
      </Button>
    </div>
  </div>
</div>

<style>
  .app-dialog-backdrop {
    padding: 20px;
    box-sizing: border-box;
  }

  .dmm-settings-dialog.app-dialog {
    width: min(440px, calc(100vw - 40px));
    height: auto;
    max-height: calc(100vh - 40px);
  }

  .app-dialog-title {
    margin: 0;
  }

  .app-dialog-body {
    overflow-y: auto;
  }

  .app-dialog-message {
    margin: 0;
    color: var(--dmm-text-main);
    font-size: 13px;
    line-height: 1.55;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .app-dialog-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 0 18px 16px;
  }
</style>
