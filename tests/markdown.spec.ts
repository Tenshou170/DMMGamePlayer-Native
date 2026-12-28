import { expect, test } from "@playwright/test";

test("renders markdown formatting and strips unsafe HTML", async ({ page }) => {
  await page.goto("/markdown.html");

  const content = page.locator("#rendered");
  await expect(content.locator("h1")).toHaveText("Release v1.2.3");
  await expect(content.locator("strong")).toHaveText("bold");
  await expect(content.locator("em")).toHaveText("italic");
  await expect(content.locator("p code")).toHaveText("inline_code");
  await expect(content.locator("blockquote")).toHaveText("A quoted note");
  await expect(content.locator("ul li")).toHaveText(["First bullet", "Second bullet"]);
  await expect(content.locator("ol li")).toHaveText(["Step one", "Step two"]);
  await expect(content.locator("pre code")).toContainText("echo");
  await expect(content.locator("hr")).toHaveCount(1);

  const link = content.locator("a");
  await expect(link).toHaveCount(1);
  await expect(link).toHaveAttribute("href", "https://example.com/release");
  await expect(link).toHaveText("release link");

  await expect(content.locator("script, img, iframe")).toHaveCount(0);
  await expect(content.locator("[onerror], [onclick]")).toHaveCount(0);
  await expect(page.locator("body")).not.toHaveAttribute("data-pwned");
});
