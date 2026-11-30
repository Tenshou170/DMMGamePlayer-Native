import { expect, test } from "@playwright/test";

test("sanitizes untrusted HTML while preserving safe formatting", async ({ page }) => {
  await page.goto("/html-sanitizer.html");

  const content = page.locator("#sanitized");
  await expect(content.locator("strong")).toHaveText("Safe formatting");
  await expect(content.locator("svg, script, iframe")).toHaveCount(0);
  await expect(content.locator("[onerror], [onclick], [onload]")).toHaveCount(0);
  await expect(content.locator("a")).not.toHaveAttribute("href", /^javascript:/i);
  await expect(page.locator("body")).not.toHaveAttribute("data-pwned");
});
