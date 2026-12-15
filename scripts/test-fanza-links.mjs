import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import ts from "typescript";

const source = await readFile(new URL("../src/lib/dmm-link-router.ts", import.meta.url), "utf8");
const { outputText } = ts.transpileModule(source, {
  compilerOptions: {
    module: ts.ModuleKind.ES2022,
    target: ts.ScriptTarget.ES2022,
  },
});
const { createDmmLinkRouter } = await import(
  `data:text/javascript;base64,${Buffer.from(outputText).toString("base64")}`
);

function createRouter() {
  const calls = { internal: [], external: [] };
  const router = createDmmLinkRouter({
    getAdultMode: () => false,
    getGames: () => [],
    translate: (key) => key,
    setStatus: () => {},
    openInternalProduct: (...args) => calls.internal.push(args),
    triggerLaunch: async () => {},
    setActiveTab: () => {},
    setAdultMode: () => {},
    showMissionModal: () => {},
    setAuthCodeInput: () => {},
    submitAuthCode: async () => {},
    openDownloadModalForGame: async () => {},
    openBrowserGameWindow: async () => {},
    launchExternalUrl: async (url) => calls.external.push(url),
  });
  return { router, calls };
}

{
  const { router, calls } = createRouter();
  router.handleBannerNavigation("/detail/app-gameplayer.dmm.co.jp/free/makedrama_cl");
  assert.deepEqual(calls.internal, [["makedrama_cl", true, undefined, undefined, "free"]]);
  assert.deepEqual(calls.external, []);
}

{
  const { router, calls } = createRouter();
  router.handleBannerNavigation(
    "https://games.dmm.co.jp/detail/app-gameplayer.dmm.co.jp/free/makedrama_cl"
  );
  assert.deepEqual(calls.internal, [["makedrama_cl", true, undefined, undefined, "free"]]);
  assert.deepEqual(calls.external, []);
}

{
  const { router, calls } = createRouter();
  router.handleBannerNavigation("/detail/app-gameplayer.dmm.com/free/gp_86ax8f7n");
  assert.deepEqual(calls.internal, [["gp_86ax8f7n", false, undefined, undefined, "free"]]);
  assert.deepEqual(calls.external, []);
}

console.log("FANZA/DMM internal product-link routing passed.");
