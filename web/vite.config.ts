import { defineConfig } from "vite";

// GitHub project Pages serves at https://<user>.github.io/<repo>/
// Change this to '/' for a user/org site or custom domain root.
export default defineConfig({
  base: "/ice-rust-game-terminal/",
  server: {
    fs: {
      // Allow serving the wasm-pack output under src/pkg
      allow: ["."],
    },
  },
  build: {
    outDir: "dist",
    emptyOutDir: true,
  },
});
