import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

// Tauri 期望固定端口，构建产物输出到 dist 供 Rust 侧加载
const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [vue()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? { protocol: "ws", host, port: 1421 }
      : undefined,
    watch: {
      ignored: [
        "**/src-tauri/**",
        "**/openclaw/state/**",
        "**/node_modules/**",
        "**/dist/**",
        "**/coverage/**",
        "**/*.log",
      ],
    },
  },
});
