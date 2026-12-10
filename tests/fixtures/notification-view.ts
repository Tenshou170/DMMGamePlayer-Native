import { mount } from "svelte";
import NotificationViewHarness from "./NotificationViewHarness.svelte";

mount(NotificationViewHarness, {
  target: document.querySelector("#app")!,
});
