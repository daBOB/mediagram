import { readFileSync } from "node:fs";
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// The page says which Spieltisch it is (the TV's home screen shows it): the version of this package,
// which is bumped with every change to the games.
const { version } = JSON.parse(readFileSync(new URL("./package.json", import.meta.url), "utf8")) as { version: string };

// `bun run dev` proxies to the Rust host on :8080 for hot-reload UI work.
export default defineConfig({
  plugins: [react()],
  define: { __SPIELTISCH_VERSION__: JSON.stringify(version) },
  server: {
    host: true,
    proxy: {
      "/ws": { target: "ws://localhost:8080", ws: true },
      "/qr.svg": "http://localhost:8080",
    },
  },
  build: { target: "es2019" },
});
