import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

const host = process.env.TAURI_DEV_HOST;

/**
 * Workaround for Vite dev server when project directory path contains `$&` characters
 * (JS String.prototype.replace interprets `$&` in CLIENT_ENTRY and breaks `/@vite/client`).
 */
function safeViteClientPlugin(): Plugin {
  return {
    name: "safe-vite-client-shim",
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        if (req.url === "/@vite/client" || req.url?.startsWith("/@vite/client?")) {
          res.statusCode = 200;
          res.setHeader("Content-Type", "text/javascript; charset=utf-8");
          res.end(`
const sheets = new Map();
export function updateStyle(id, content) {
  let style = sheets.get(id);
  if (!style) {
    style = document.createElement("style");
    style.setAttribute("type", "text/css");
    style.setAttribute("data-vite-dev-id", id);
    document.head.appendChild(style);
    sheets.set(id, style);
  }
  style.textContent = content;
}
export function removeStyle(id) {
  const style = sheets.get(id);
  if (style) {
    document.head.removeChild(style);
    sheets.delete(id);
  }
}
export function createHotContext() {
  return {
    data: {},
    accept() {},
    acceptExports() {},
    dispose() {},
    prune() {},
    decline() {},
    invalidate() { location.reload(); },
    on() {},
    off() {},
    send() {},
  };
}
export function injectQuery(url) { return url; }
`);
          return;
        }
        next();
      });
    },
  };
}

export default defineConfig(async () => ({
  plugins: [safeViteClientPlugin(), react(), tailwindcss()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || "127.0.0.1",
    hmr: false,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
}));
