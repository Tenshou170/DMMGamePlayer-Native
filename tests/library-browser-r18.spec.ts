import { expect, test } from "@playwright/test";

test("shows the R18 badge only on adult browser games", async ({ page }) => {
  await page.goto("/library-view.html");

  const adultCard = page.locator(".browser-card").filter({ hasText: "Zeta adult browser" });
  const generalCard = page.locator(".browser-card").filter({ hasText: "Alpha general browser" });

  await expect(adultCard.locator(".card-badge-chip--adult")).toHaveText("R18");
  await expect(generalCard.locator(".card-badge-chip--adult")).toHaveCount(0);
  await expect(
    adultCard.getByRole("button", { name: "This browser game's type is unavailable." }),
  ).toBeDisabled();
});

test("pins and unpins browser games and updates Favorites-only results", async ({ page }) => {
  await page.goto("/library-view.html");

  const generalCard = page.locator(".browser-card").filter({ hasText: "Alpha general browser" });
  const pinButton = generalCard.getByRole("button", { name: "Pin to top" });
  await pinButton.click();
  await expect(generalCard.getByRole("button", { name: "Unpin from top" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );

  await page.getByLabel("Favorites only").check();
  await expect(page.locator(".browser-card")).toHaveCount(3);

  const unpinButton = generalCard.getByRole("button", { name: "Unpin from top" });
  await unpinButton.click();
  await expect(page.locator(".browser-card")).toHaveCount(2);
});

test("applies relevant library filters, sorting, and counts to browser games", async ({ page }) => {
  await page.goto("/library-view.html");

  await expect(page.getByRole("combobox", { name: "Status" })).toHaveCount(0);
  await expect(page.getByText("Update available", { exact: true })).toHaveCount(0);
  await expect(page.locator(".games-count-label")).toHaveText("3 titles");
  await expect(page.locator(".floor-filter-count").nth(0)).toHaveText("3");
  await expect(page.locator(".floor-filter-count").nth(1)).toHaveText("2");
  await expect(page.locator(".floor-filter-count").nth(2)).toHaveText("1");

  const sort = page.getByRole("combobox", { name: "Sort games" });
  await sort.click();
  await page.getByRole("option", { name: "Title", exact: true }).click();
  const initialOrder = await page.locator(".browser-card .game-card-title").allTextContents();
  expect(initialOrder).toEqual([
    "Alpha general browser",
    "Beta favorite general",
    "Zeta adult browser",
  ]);

  await sort.click();
  await page.getByRole("option", { name: "Playtime", exact: true }).click();
  const playtimeOrder = await page.locator(".browser-card .game-card-title").allTextContents();
  expect(playtimeOrder).toEqual([
    "Beta favorite general",
    "Zeta adult browser",
    "Alpha general browser",
  ]);

  await page.getByPlaceholder("Search by title").fill("favorite-general-browser");
  await expect(page.locator(".games-count-label")).toHaveText("1 title");
  await page.getByPlaceholder("Search by title").fill("");

  await page.getByLabel("Favorites only").check();
  await expect(page.locator(".games-count-label")).toHaveText("2 titles");
  await expect(page.locator(".browser-card")).toHaveCount(2);

  await page.locator(".floor-filter-btn-wrap").nth(2).getByRole("button").click();
  await expect(page.locator(".games-count-label")).toHaveText("1 title");
  await expect(page.locator(".browser-card .game-card-title")).toHaveText("Zeta adult browser");
});
