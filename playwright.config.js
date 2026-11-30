import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./tests",
  reporter: "list",
  use: {
    baseURL: "http://127.0.0.1:4175",
    headless: true,
  },
  webServer: {
    command: "vite --config tests/vite.config.js",
    url: "http://127.0.0.1:4175/locale-smoke.html",
    reuseExistingServer: !process.env.CI,
    timeout: 30_000,
  },
});
