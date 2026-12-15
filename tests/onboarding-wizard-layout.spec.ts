import { expect, test } from "@playwright/test";

test("keeps onboarding steps symmetric and helper copy aligned with its checkbox", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1024, height: 768 });
  await page.goto("/onboarding-wizard.html");
  const steps = page.locator(".onboarding-step");
  await expect(steps).toHaveCount(5);
  const bounds = await steps.evaluateAll((elements) =>
    elements.map((element) => {
      const rect = element.getBoundingClientRect();
      return { x: rect.x, y: rect.y, width: rect.width };
    })
  );
  expect(
    Math.max(...bounds.map((rect) => rect.width)) - Math.min(...bounds.map((rect) => rect.width))
  ).toBeLessThan(1);
  expect(
    Math.max(...bounds.map((rect) => rect.y)) - Math.min(...bounds.map((rect) => rect.y))
  ).toBeLessThan(1);

  const inactiveConnector = await steps
    .nth(2)
    .evaluate((element) => getComputedStyle(element, "::before").backgroundColor);
  await page.getByRole("button", { name: "Next" }).click();
  const activeColor = await page
    .locator(".onboarding-step.active .onboarding-step-index")
    .evaluate((element) => getComputedStyle(element).backgroundColor);
  const doneMarkerColor = await steps
    .nth(0)
    .locator(".onboarding-step-index")
    .evaluate((element) => getComputedStyle(element).backgroundColor);
  const pendingMarkerColor = await steps
    .nth(2)
    .locator(".onboarding-step-index")
    .evaluate((element) => getComputedStyle(element).backgroundColor);
  const completedConnector = await steps
    .nth(1)
    .evaluate((element) => getComputedStyle(element, "::before").backgroundColor);
  const nextConnector = await steps
    .nth(2)
    .evaluate((element) => getComputedStyle(element, "::before").backgroundColor);
  expect(completedConnector).toBe(activeColor);
  expect(nextConnector).toBe(inactiveConnector);
  expect(doneMarkerColor).not.toBe(activeColor);
  expect(doneMarkerColor).not.toBe(pendingMarkerColor);

  await page.getByRole("button", { name: "Next" }).click();
  await page.getByRole("button", { name: "Next" }).click();
  await page.getByRole("button", { name: "Next" }).click();

  const label = page.locator(".onboarding-check-group .onboarding-check span");
  const hint = page.locator(".onboarding-check-group .onboarding-hint");
  const labelX = await label.evaluate((element) => element.getBoundingClientRect().x);
  const hintX = await hint.evaluate((element) => element.getBoundingClientRect().x);
  expect(Math.abs(labelX - hintX)).toBeLessThan(1);
});

test("offers install location and optional bandwidth controls during setup", async ({ page }) => {
  await page.goto("/onboarding-wizard.html");
  await page.getByRole("button", { name: "Next" }).click();
  await page.getByRole("button", { name: "Next" }).click();
  await page.getByRole("button", { name: "Next" }).click();

  await expect(page.getByRole("heading", { name: "Downloads" })).toBeVisible();
  await expect(page.getByLabel("Default install location:")).toBeVisible();
  await expect(page.getByRole("button", { name: "Browse" })).toBeVisible();

  const speedLimit = page.getByRole("combobox", { name: "Download speed limit" });
  await expect(speedLimit).toContainText("Unlimited");
  await speedLimit.click();
  await page.getByRole("option", { name: "5 MB/s", exact: true }).click();
  await expect(speedLimit).toContainText("5 MB/s");
});
