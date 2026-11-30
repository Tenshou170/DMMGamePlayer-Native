import { expect, test } from "@playwright/test";

test("switches locale and translates typed and local backend errors", async ({ page }) => {
  await page.goto("/locale-smoke.html");

  const language = page.getByLabel("Language");
  const authError = page.locator("#auth-error");
  const httpError = page.locator("#http-error");
  const maintenance = page.locator("#maintenance-error");
  const localError = page.locator("#local-error");

  await expect(language).toHaveValue("ja");
  await expect(page.locator("html")).toHaveAttribute("lang", "ja");
  await expect(authError).toHaveText("ログインしていません");
  await expect(httpError).toHaveText("/v5/mygames が HTTP 503 を返しました");
  await expect(maintenance).toHaveText("DMMサービスはメンテナンス中です。しばらくしてから再試行してください。");
  await expect(localError).toHaveText("フォルダを開けませんでした: /tmp/test-game");

  await language.selectOption("en");
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  await expect(authError).toHaveText("Not logged in");
  await expect(httpError).toHaveText("/v5/mygames returned HTTP 503");
  await expect(maintenance).toHaveText("DMM services are currently under maintenance. Please try again later.");
  await expect(localError).toHaveText("Could not open the folder: /tmp/test-game");

  await page.reload();
  await expect(language).toHaveValue("en");
  await expect(authError).toHaveText("Not logged in");
  await expect(httpError).toHaveText("/v5/mygames returned HTTP 503");
  await expect(maintenance).toHaveText("DMM services are currently under maintenance. Please try again later.");
  await expect(localError).toHaveText("Could not open the folder: /tmp/test-game");
});
