import { expect, test } from "@playwright/test";

test("download progress and queue controls expose accessible names and state", async ({ page }) => {
  await page.goto("/download-dock.html");

  const progress = page.getByRole("progressbar", { name: "Download progress for Test game" });
  await expect(progress).toHaveAttribute("aria-valuemin", "0");
  await expect(progress).toHaveAttribute("aria-valuemax", "100");
  await expect(progress).toHaveAttribute("aria-valuenow", "42");
  await expect(page.getByRole("button", { name: "Pause" })).toBeVisible();

  const queueToggle = page.getByRole("button", { name: "Queued downloads (2)" });
  await expect(queueToggle).toHaveAttribute("aria-expanded", "false");
  await queueToggle.focus();
  await page.keyboard.press("Enter");
  await expect(queueToggle).toHaveAttribute("aria-expanded", "true");
  await expect(page.getByText("Queued game 2")).toBeVisible();
  await expect(page.getByRole("button", { name: "Start now" })).toHaveCount(2);
});
