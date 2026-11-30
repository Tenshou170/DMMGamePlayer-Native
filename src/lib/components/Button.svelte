<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  export type ButtonVariant =
    | "primary"
    | "secondary"
    | "flat"
    | "accent"
    | "danger"
    | "link"
    | "icon";
  export type ButtonSize = "sm" | "md" | "lg";
  export type ButtonAlignment = "center" | "start";

  type Props = Omit<HTMLButtonAttributes, "class"> & {
    variant?: ButtonVariant;
    size?: ButtonSize;
    align?: ButtonAlignment;
    fullWidth?: boolean;
    iconOnly?: boolean;
    class?: string;
    children: Snippet;
  };

  let {
    variant = "secondary",
    size = "md",
    align = "center",
    fullWidth = false,
    iconOnly = false,
    class: className = "",
    type = "button",
    children,
    ...attributes
  }: Props = $props();

  const classes = $derived(
    [
      "ui-button",
      `ui-button--${variant}`,
      `ui-button--${size}`,
      align === "start" && "ui-button--align-start",
      fullWidth && "ui-button--full-width",
      iconOnly && "ui-button--icon-only",
      className,
    ]
      .filter(Boolean)
      .join(" "),
  );
</script>

<button class={classes} {type} {...attributes}>
  {@render children()}
</button>
