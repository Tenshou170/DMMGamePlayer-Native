import { mount } from "svelte";
import MissionTreeHarness from "./MissionTreeHarness.svelte";

mount(MissionTreeHarness, {
  target: document.querySelector("#app")!,
});
