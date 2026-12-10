import { expect, test } from "@playwright/test";

test("renders menu actions and closes after an action is selected", async ({ page }) => {
  await page.goto("/context-menu.html");

  await expect(page.getByRole("menu")).toBeVisible();
  await expect(page.getByRole("separator")).toHaveCount(1);
  await expect(page.getByRole("menuitem", { name: "Unavailable" })).toBeDisabled();

  await page.getByRole("menuitem", { name: "Open game" }).click();
  await expect(page.getByRole("menu")).toHaveCount(0);
  await expect(page.getByTestId("selected-action")).toHaveText("open");
});
