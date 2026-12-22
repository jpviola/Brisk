import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

// Every internal page is served from brisk://<host>/ with shared files under /assets/.
export default defineConfig({
  base: "/",
  build: {
    outDir: "dist",
    emptyOutDir: true,
    rollupOptions: {
      input: {
        topbar: resolve(__dirname, "topbar/index.html"),
        newtab: resolve(__dirname, "newtab/index.html"),
        blocked: resolve(__dirname, "blocked/index.html"),
        setup: resolve(__dirname, "setup/index.html"),
        family: resolve(__dirname, "family/index.html"),
        panel: resolve(__dirname, "panel/index.html"),
      },
    },
  },
  test: {
    environment: "jsdom",
    globals: true,
  },
});
