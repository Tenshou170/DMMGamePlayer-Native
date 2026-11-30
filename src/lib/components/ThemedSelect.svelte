<script lang="ts">
  type SelectOption = {
    value: string;
    label: string;
    disabled?: boolean;
  };

  let {
    value = $bindable<string | null>(""),
    options,
    id,
    class: className = "",
    disabled = false,
    ariaLabel,
    onChange,
  }: {
    value?: string | null;
    options: SelectOption[];
    id?: string;
    class?: string;
    disabled?: boolean;
    ariaLabel?: string;
    onChange?: (value: string) => void;
  } = $props();

  const generatedId = $props.id();
  let triggerId = $derived(id ?? generatedId);
  const listboxId = `${generatedId}-options`;
  let root = $state<HTMLDivElement | null>(null);
  let trigger = $state<HTMLButtonElement | null>(null);
  let listbox = $state<HTMLDivElement | null>(null);
  let open = $state(false);
  let activeIndex = $state(-1);
  let position = $state({ top: 0, left: 0, width: 0, maxHeight: 280 });

  let selectedIndex = $derived(options.findIndex((option) => option.value === value));
  let selectedOption = $derived(options[selectedIndex] ?? null);

  function updatePosition() {
    const rect = trigger?.getBoundingClientRect();
    if (!rect) return;

    const width = Math.min(Math.max(rect.width, 200), window.innerWidth - 16);
    const desiredHeight = Math.min(Math.max(options.length, 1) * 36 + 8, 280);
    const spaceBelow = window.innerHeight - rect.bottom - 8;
    const spaceAbove = rect.top - 8;
    const openAbove = spaceBelow < Math.min(desiredHeight, 180) && spaceAbove > spaceBelow;
    const maxHeight = Math.max(80, Math.min(desiredHeight, openAbove ? spaceAbove : spaceBelow));

    position = {
      top: openAbove ? Math.max(8, rect.top - maxHeight - 4) : rect.bottom + 4,
      left: Math.max(8, Math.min(rect.left, window.innerWidth - width - 8)),
      width,
      maxHeight,
    };
  }

  function closeMenu() {
    open = false;
  }

  function openMenu() {
    if (disabled || options.length === 0) return;
    activeIndex = selectedIndex >= 0 ? selectedIndex : options.findIndex((option) => !option.disabled);
    open = true;
    updatePosition();
  }

  function chooseOption(index: number) {
    const option = options[index];
    if (!option || option.disabled) return;
    value = option.value;
    onChange?.(option.value);
    closeMenu();
  }

  function moveActive(direction: number) {
    if (options.length === 0) return;
    let index = activeIndex;
    for (let count = 0; count < options.length; count += 1) {
      index = (index + direction + options.length) % options.length;
      if (!options[index].disabled) {
        activeIndex = index;
        return;
      }
    }
  }

  function onTriggerKeydown(event: KeyboardEvent) {
    if (!open) {
      if (event.key === "ArrowDown" || event.key === "ArrowUp" || event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        openMenu();
        if (event.key === "ArrowUp") moveActive(-1);
        return;
      }
      return;
    }

    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      moveActive(event.key === "ArrowDown" ? 1 : -1);
    } else if (event.key === "Home" || event.key === "End") {
      event.preventDefault();
      const step = event.key === "Home" ? 1 : -1;
      let index = event.key === "Home" ? 0 : options.length - 1;
      while (options[index]?.disabled && index >= 0 && index < options.length) index += step;
      if (index >= 0 && index < options.length) activeIndex = index;
    } else if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      chooseOption(activeIndex);
    } else if (event.key === "Escape" || event.key === "Tab") {
      closeMenu();
    }
  }

  $effect(() => {
    if (!open) return;

    const onOutsidePointer = (event: PointerEvent) => {
      if (!root?.contains(event.target as Node)) closeMenu();
    };
    document.addEventListener("pointerdown", onOutsidePointer, true);
    window.addEventListener("resize", updatePosition);
    window.addEventListener("scroll", updatePosition, true);
    return () => {
      document.removeEventListener("pointerdown", onOutsidePointer, true);
      window.removeEventListener("resize", updatePosition);
      window.removeEventListener("scroll", updatePosition, true);
    };
  });

  $effect(() => {
    if (open && activeIndex >= 0) {
      listbox?.children.item(activeIndex)?.scrollIntoView({ block: "nearest" });
    }
  });
</script>

<div bind:this={root} class={`themed-select ${className}`}>
  <button
    bind:this={trigger}
    id={triggerId}
    class={`themed-select-trigger ${className}`}
    type="button"
    role="combobox"
    aria-label={ariaLabel}
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-controls={open ? listboxId : undefined}
    aria-activedescendant={open && activeIndex >= 0 ? `${listboxId}-${activeIndex}` : undefined}
    aria-disabled={disabled}
    {disabled}
    onkeydown={onTriggerKeydown}
    onclick={() => (open ? closeMenu() : openMenu())}
  >
    <span class="themed-select-value">{selectedOption?.label ?? value ?? ""}</span>
    <svg class="themed-select-chevron" viewBox="0 0 12 12" aria-hidden="true">
      <path d="m2 4 4 4 4-4" />
    </svg>
  </button>

  {#if open}
    <div
      bind:this={listbox}
      id={listboxId}
      class="themed-select-listbox"
      role="listbox"
      style={`top:${position.top}px;left:${position.left}px;width:${position.width}px;max-height:${position.maxHeight}px`}
    >
      {#each options as option, index (`${option.value}_${index}`)}
        <button
          id={`${listboxId}-${index}`}
          class="themed-select-option"
          class:active={activeIndex === index}
          class:selected={value === option.value}
          type="button"
          role="option"
          aria-selected={value === option.value}
          aria-disabled={option.disabled || undefined}
          tabindex="-1"
          disabled={option.disabled}
          onmousedown={(event) => event.preventDefault()}
          onmouseenter={() => {
            if (!option.disabled) activeIndex = index;
          }}
          onclick={() => chooseOption(index)}
        >
          {option.label}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .themed-select {
    position: relative;
    min-width: 0;
    width: 100%;
  }

  .themed-select-trigger {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    width: 100%;
    min-width: 0;
    height: var(--dmm-control-h);
    padding: 0 10px;
    border: 1px solid var(--dmm-border-strong);
    border-radius: var(--dmm-control-radius);
    background: var(--dmm-surface);
    color: var(--dmm-text-main);
    font: inherit;
    font-size: 12px;
    text-align: left;
    cursor: pointer;
  }

  .themed-select-trigger:hover:not(:disabled),
  .themed-select-trigger[aria-expanded="true"] {
    border-color: var(--dmm-focus-ring);
  }

  .themed-select-trigger:disabled {
    background: var(--dmm-surface-sunken);
    color: var(--dmm-text-muted);
    cursor: not-allowed;
  }

  .themed-select-value {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .themed-select-chevron {
    width: 12px;
    height: 12px;
    flex: 0 0 auto;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
  }

  .themed-select-listbox {
    position: fixed;
    z-index: 10000;
    overflow-y: auto;
    padding: 4px;
    border: 1px solid var(--dmm-border-strong);
    border-radius: var(--dmm-control-radius);
    background: var(--dmm-surface);
    box-shadow: var(--dmm-shadow-menu);
    color: var(--dmm-text-main);
    font-size: 12px;
  }

  .themed-select-option {
    display: block;
    width: 100%;
    min-height: 32px;
    padding: 6px 9px;
    border: 0;
    border-radius: 3px;
    background: transparent;
    color: var(--dmm-text-main);
    font: inherit;
    font-size: 12px;
    text-align: left;
    cursor: pointer;
  }

  .themed-select-option:hover,
  .themed-select-option.active {
    background: var(--dmm-surface-muted);
  }

  .themed-select-option.selected {
    background: var(--dmm-info-bg);
    color: var(--dmm-info-text);
  }

  .themed-select-option:disabled {
    color: var(--dmm-text-muted);
    cursor: not-allowed;
  }

  @media (prefers-reduced-motion: reduce) {
    .themed-select-trigger,
    .themed-select-option {
      transition: none;
    }
  }
</style>
