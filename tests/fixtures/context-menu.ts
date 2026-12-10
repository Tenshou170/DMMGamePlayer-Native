import { mount } from "svelte";
import ContextMenuHarness from "./ContextMenuHarness.svelte";

mount(ContextMenuHarness, {
  target: document.querySelector("#app")!,
});
