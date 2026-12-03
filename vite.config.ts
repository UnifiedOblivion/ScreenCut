import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { resolve } from "node:path";

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 1437, strictPort: true, watch: { ignored: ["**/src-tauri/**", "**/docs/**"] } },
  build: {
    target: "es2022",
    cssMinify: true,
    modulePreload: false,
    rollupOptions: {
      input: {
        editor: resolve(__dirname, "editor.html"),
        settings: resolve(__dirname, "settings.html"),
        history: resolve(__dirname, "history.html"),
      },
    },
  },
});
