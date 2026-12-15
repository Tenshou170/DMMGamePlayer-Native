import { expect, test } from "@playwright/test";

test("renders nested missions and prevents actions on locked steps", async ({ page }) => {
  await page.goto("/mission-tree.html");

  await expect(page.getByText("Nested mission", { exact: true })).toBeVisible();
  const lockedCard = page
    .locator(".mission-step-tree")
    .first()
    .locator(".mission-step-card.locked")
    .filter({ hasText: "Locked mission" });
  await expect(lockedCard).toContainText("Locked mission");
  await expect(lockedCard).toContainText(
    "This mission unlocks after all missions in the previous step are completed."
  );
  await expect(lockedCard.getByRole("button")).toHaveCount(0);
  const lockedChildCard = page
    .locator(".mission-step-card.locked")
    .filter({ hasText: "Locked child mission" });
  await expect(lockedChildCard).toContainText(
    "This mission unlocks after all missions in the previous step are completed."
  );
  await expect(lockedChildCard.getByRole("button")).toHaveCount(0);

  const sequenceTree = page.locator(".mission-step-tree").nth(1);
  await expect(sequenceTree.locator(".mission-step-card").first()).not.toHaveClass(/locked/);
  const sequenceLockedCard = sequenceTree
    .locator(".mission-step-card.locked")
    .filter({ hasText: "Sequence locked mission" });
  await expect(sequenceLockedCard).toContainText(
    "This mission unlocks after all missions in the previous step are completed."
  );
  await expect(sequenceLockedCard.getByRole("button")).toHaveCount(0);

  const activeCard = page
    .locator(".mission-step-card")
    .filter({ hasText: "Active mission" })
    .first();
  await activeCard.getByRole("button", { name: "Mission details" }).click();
  await expect(page.getByTestId("opened-id")).toHaveText("active");
  await activeCard.getByRole("button", { name: "Challenge" }).click();
  await expect(page.getByTestId("challenged-id")).toHaveText("active");

  await page.getByRole("link", { name: "Related game" }).click();
  await expect(page.getByTestId("opened-link")).toHaveText("https://example.test/related");
});
