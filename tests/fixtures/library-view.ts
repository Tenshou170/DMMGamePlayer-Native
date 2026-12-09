import { mount } from "svelte";
import LibraryViewHarness from "./LibraryViewHarness.svelte";

mount(LibraryViewHarness, {
  target: document.querySelector("#app")!,
});
