import { defineConfig, type Plugin } from "vitest/config";
import react from "@vitejs/plugin-react";
import { cpSync } from "node:fs";
import { resolve } from "node:path";

/** Excalidraw's fonts, served to the draw page from brisk://draw/fonts/<Family>/<file>.woff2. */
function excalidrawFonts(): Plugin {
  return {
    name: "excalidraw-fonts",
    apply: "build",
    closeBundle() {
      cpSync(resolve(__dirname, "node_modules/@excalidraw/excalidraw/dist/prod/fonts"), resolve(__dirname, "dist/fonts"), { recursive: true });
    },
  };
}

// Every internal page is served from brisk://<host>/ with shared files under /assets/.
export default defineConfig({
  base: "/",
  plugins: [react(), excalidrawFonts()],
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
        draw: resolve(__dirname, "draw/index.html"),
        pdf: resolve(__dirname, "pdf/index.html"),
      },
    },
  },
  test: {
    environment: "jsdom",
    globals: true,
  },
});
