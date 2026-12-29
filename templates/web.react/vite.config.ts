import react from "@vitejs/plugin-react";
// {if:web.tauri.android}
import { loadEnv } from "vite";
// {endif:web.tauri.android}
import { defineConfig } from "vitest/config";
// {if:web.pwa}
import { serviceWorker } from "./vite-sw.ts";
// {endif:web.pwa}

// {if:web.tauri.android}
// `cargo tauri android dev` sets it to the address a phone reaches this
// machine at; unset, the server stays on localhost.
const { TAURI_DEV_HOST: host } = loadEnv("development", ".", "TAURI_");

// {endif:web.tauri.android}
export default defineConfig({
  // {ifnot:web.pwa}
  plugins: [react()],
  // {endif:web.pwa}
  // {if:web.pwa}
  plugins: [react(), serviceWorker()],
  // {endif:web.pwa}
  // {if:web.tauri.android}
  server: {
    // The port of `devUrl` in `src-tauri/tauri.conf.json`.
    port: 5173,
    strictPort: true,
    host: host || false,
    // Live reload on the phone: its own socket on the address above.
    hmr: host ? { protocol: "ws", host, port: 1421 } : true,
    // Cargo writes there while the app builds.
    watch: { ignored: ["**/src-tauri/**"] },
  },
  // {endif:web.tauri.android}
  test: {
    environment: "jsdom",
    setupFiles: ["./src/setup-tests.ts"],
  },
});
