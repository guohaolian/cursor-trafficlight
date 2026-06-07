import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import path from "node:path";

const host = process.env.TAURI_DEV_HOST;
const root = process.cwd();

function shouldWatchFile(filePath: string): boolean {
  const relative = path.relative(root, filePath).replace(/\\/g, "/");
  if (!relative || relative.startsWith("..")) return false;
  if (relative === "index.html") return true;
  if (relative === "vite.config.ts") return true;
  if (relative.startsWith("src/")) return true;
  return false;
}

// https://vite.dev/config/
export default defineConfig(async () => ({
  plugins: [vue()],

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    // 1420 在 Windows Hyper-V 保留段 1366-1465 内，会触发 EACCES
    port: 4317,
    strictPort: true,
    host: host || "127.0.0.1",
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 4318,
        }
      : undefined,
    watch: {
      // 只监听前端源码，避免 Cursor 打开工作区时写入 .cursor/ 等文件触发整页重载
      ignored: (watchPath) => !shouldWatchFile(watchPath),
    },
  },
}));
