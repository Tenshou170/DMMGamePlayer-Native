import { expect, test } from "@playwright/test";

test("marks all unread notifications from one click and ignores repeat clicks while pending", async ({
  page,
}) => {
  await page.goto("/notification-view.html");

  const markAllButton = page.getByRole("button", { name: "Mark all as read" });
  await expect(markAllButton).toBeEnabled();
  await markAllButton.click();

  await expect(markAllButton).toBeDisabled();
  await expect(page.getByTestId("marked-id-groups")).toHaveText("[[101,202,303,404]]");
  await expect(page.getByText("Unread (0)")).toBeVisible();
  await expect(markAllButton).toBeDisabled();
});
