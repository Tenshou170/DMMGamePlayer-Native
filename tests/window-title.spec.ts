import { expect, test } from "@playwright/test";
import { APP_DISPLAY_NAME, buildWindowTitle } from "../src/lib/window-title";

test("formats page and active service in the window title", () => {
  expect(buildWindowTitle("Store", "DMM GAMES")).toBe("Store | DMM GAMES");
});

test("falls back to the application name when title context is missing", () => {
  expect(buildWindowTitle(null, "DMM GAMES")).toBe(APP_DISPLAY_NAME);
  expect(buildWindowTitle("Store", null)).toBe(APP_DISPLAY_NAME);
  expect(buildWindowTitle("  ", "DMM GAMES")).toBe(APP_DISPLAY_NAME);
});
