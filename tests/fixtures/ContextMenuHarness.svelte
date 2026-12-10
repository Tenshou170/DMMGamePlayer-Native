<script lang="ts">
  import AppContextMenu, {
    type ContextMenuState,
  } from "../../src/lib/components/AppContextMenu.svelte";

  let selectedAction = $state("");
  let menu = $state<ContextMenuState | null>({
    x: 16,
    y: 16,
    items: [
      { label: "Open game", icon: "play", action: () => (selectedAction = "open") },
      { separator: true, label: "" },
      { label: "Unavailable", disabled: true, action: () => (selectedAction = "disabled") },
    ],
  });
  let menuElement = $state<HTMLDivElement | null>(null);
</script>

<AppContextMenu
  {menu}
  bind:element={menuElement}
  onClose={() => (menu = null)}
/>

<output data-testid="selected-action">{selectedAction}</output>
