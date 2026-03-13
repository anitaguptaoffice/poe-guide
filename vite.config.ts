import { defineConfig } from "vite";
import { resolve } from "node:path";

export default defineConfig({
  root: "src",
  clearScreen: false,
  build: {
    rollupOptions: {
      input: {
        main: resolve(__dirname, "src/index.html"),
        overlay: resolve(__dirname, "src/overlay.html")
      }
    },
    outDir: "../dist",
    emptyOutDir: true
  },
  server: {
    port: 1420,
    strictPort: true
  }
});
