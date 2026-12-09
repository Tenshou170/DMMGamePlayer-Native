import { mount } from "svelte";
import OnboardingWizardHarness from "./OnboardingWizardHarness.svelte";

mount(OnboardingWizardHarness, {
  target: document.querySelector("#app")!,
});
