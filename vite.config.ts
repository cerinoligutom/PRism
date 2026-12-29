import { defineConfig } from "vitest/config";
import vue from "@vitejs/plugin-vue";
import tailwindcss from "@tailwindcss/vite";
import { fileURLToPath, URL } from "node:url";

import { pxToRem } from "./scripts/lib/pxToRem.ts";

// Tauri exposes the dev host on a known env when running `tauri dev`.
// We bind explicitly so the webview can reach Vite over the network.
const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [vue(), tailwindcss()],
  css: { postcss: { plugins: [pxToRem()] } },
  resolve: {
    alias: {
      "@": fileURLToPath(new URL("./src", import.meta.url)),
    },
  },
  test: {
    environment: "happy-dom",
    include: ["src/**/*.test.ts", "scripts/**/*.test.ts", "website/.vitepress/**/*.test.ts"],
    setupFiles: ["src/testing/fixedClock.ts", "src/testing/noBackend.ts"],
    // Every file still gets a window of its own, but not a process of its own.
    // Starting that and loading happy-dom took longer than most of the tests.
    pool: "vmForks",
  },
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    host: host || false,
    ws: host
      ? {
          protocol: "ws",
          host,
          port: 5174,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
  envPrefix: ["VITE_", "TAURI_ENV_*"],
  build: {
    // What macOS 13.3 brings, the oldest version PRism runs on. WebView2 on
    // Windows updates itself.
    target:
      process.env.TAURI_ENV_PLATFORM === "windows" ? "chrome120" : "safari16.4",
    minify: !process.env.TAURI_ENV_DEBUG,
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
  },
});
