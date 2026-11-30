import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

export default defineConfig({
  root: "tests/fixtures",
  plugins: [svelte()],
  server: {
    host: "127.0.0.1",
    port: 4175,
    strictPort: true,
  },
});
