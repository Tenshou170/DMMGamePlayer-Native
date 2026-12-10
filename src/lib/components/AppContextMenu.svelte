<script module lang="ts">
  import type { IconName } from "./Icon.svelte";

  export type ContextMenuItem = {
    label: string;
    action?: () => void;
    danger?: boolean;
    disabled?: boolean;
    icon?: IconName;
    separator?: boolean;
  };

  export type ContextMenuState = {
    x: number;
    y: number;
    items: ContextMenuItem[];
    productId?: string;
  };
</script>

<script lang="ts">
  import Icon from "./Icon.svelte";

  let {
    menu,
    element = $bindable<HTMLDivElement | null>(null),
    onClose,
  }: {
    menu: ContextMenuState | null;
    element?: HTMLDivElement | null;
    onClose: () => void;
  } = $props();
</script>

{#if menu}
  <div
    class="app-context-menu"
    bind:this={element}
    style={`left:${menu.x}px;top:${menu.y}px`}
    role="menu"
    tabindex="-1"
    onclick={(event) => event.stopPropagation()}
    onkeydown={(event) => event.stopPropagation()}
  >
    {#each menu.items as item, index (index)}
      {#if item.separator}
        <div class="ctx-sep" role="separator"></div>
      {:else}
        <button
          type="button"
          role="menuitem"
          class:danger={item.danger}
          disabled={item.disabled}
          onclick={() => {
            onClose();
            item.action?.();
          }}
        >
          <span class="ctx-icon" aria-hidden="true">
            {#if item.icon}<Icon name={item.icon} size={13} />{/if}
          </span>
          <span class="ctx-label">{item.label}</span>
        </button>
      {/if}
    {/each}
  </div>
{/if}

<style>
  .app-context-menu {
    position: fixed;
    z-index: 900;
    min-width: 248px;
    max-width: calc(100vw - 12px);
    max-height: calc(100vh - 12px);
    overflow-y: auto;
    overscroll-behavior: contain;
    background: var(--dmm-surface);
    border: 1px solid var(--dmm-gray-border);
    border-radius: 4px;
    box-shadow: var(--dmm-shadow-menu);
    padding: 4px 0;
    display: flex;
    flex-direction: column;
  }

  .app-context-menu button {
    display: flex;
    align-items: center;
    gap: 10px;
    background: transparent;
    border: none;
    padding: 9px 14px;
    text-align: left;
    font-size: 12px;
    cursor: pointer;
    white-space: nowrap;
    color: var(--dmm-text-main);
  }

  .app-context-menu button:hover:not(:disabled) {
    background: var(--dmm-surface-sunken);
  }

  .app-context-menu button:disabled {
    color: var(--dmm-text-muted);
    cursor: default;
  }

  .ctx-icon {
    width: 16px;
    flex: 0 0 16px;
    text-align: center;
    font-size: 13px;
    color: var(--dmm-text-muted);
  }

  .ctx-label {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ctx-sep {
    height: 1px;
    margin: 5px 0;
    background: var(--dmm-gray-border);
  }

  .app-context-menu button.danger {
    color: var(--dmm-danger);
  }

  .app-context-menu button.danger:hover {
    background: var(--dmm-danger-bg);
  }
</style>
