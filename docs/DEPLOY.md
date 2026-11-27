# Deploying to GitHub Pages

This project builds a static site: Rust → WebAssembly (`wasm-pack`), then Vite bundles HTML/CSS/JS + the `.wasm` file into `web/dist/`. GitHub Pages serves that folder.

## Prerequisites (local or CI)

1. **Rust** (stable) — https://rustup.rs/
2. **WASM target**

   ```bash
   rustup target add wasm32-unknown-unknown
   ```

3. **wasm-pack**

   ```bash
   cargo install wasm-pack
   ```

4. **Node.js 20+** and npm

## Local production build

From the repository root:

```bash
cd web
npm ci          # or: npm install
npm run build   # wasm-pack + tsc + vite build
```

Output is written to `web/dist/`. Preview it with:

```bash
npm run preview
```

Because Vite’s `base` is set to `/ice-rust-game-terminal/`, the preview URL path includes that prefix (same as GitHub project Pages).

## Configure Vite `base` for your repo

In [`web/vite.config.ts`](../web/vite.config.ts):

```ts
base: "/ice-rust-game-terminal/",
```

| Hosting situation | Set `base` to |
|-------------------|---------------|
| Project site: `https://<user>.github.io/<repo>/` | `'/<repo>/'` (default) |
| User/org site: `https://<user>.github.io/` | `'/'` |
| Custom domain at site root | `'/'` |

If the browser loads a blank page or 404s on JS/WASM assets after deploy, the `base` almost always does not match the Pages URL.

## Enable GitHub Pages (Actions)

1. Push this repository to GitHub.
2. Open **Settings → Pages**.
3. Under **Build and deployment → Source**, choose **GitHub Actions**.
4. Push to `main` (or run the **Deploy to GitHub Pages** workflow manually under the **Actions** tab).

The workflow [`.github/workflows/deploy-pages.yml`](../.github/workflows/deploy-pages.yml) will:

1. Install Rust, the `wasm32-unknown-unknown` target, and `wasm-pack`
2. Install Node and run `npm ci` in `web/`
3. Run `npm run build` (WASM + Vite)
4. Upload `web/dist` and deploy with `actions/deploy-pages`

After the first successful run, the site is available at:

`https://<your-user-or-org>.github.io/ice-rust-game-terminal/`

(Rename the path segment if you change the repository name and update `base` accordingly.)

## Manual deploy without Actions

You can also upload `web/dist` with any static host. For the [`peaceiris/actions-gh-pages`](https://github.com/peaceiris/actions-gh-pages) pattern or the `gh-pages` branch approach, publish the contents of `web/dist` (not the repo root). Prefer the official Pages Actions flow above when possible.

## Troubleshooting

| Symptom | Likely cause | Fix |
|---------|--------------|-----|
| Blank page; console 404 on `/assets/...` | Wrong Vite `base` | Match `base` to the Pages path (see table above) |
| `Failed to start` / WASM MIME or fetch error | Stale or missing `pkg`, or wrong asset URL | Rebuild with `npm run build`; confirm `base`; GitHub Pages serves `.wasm` as `application/wasm` for Actions deploys |
| TypeScript / Vite cannot resolve `./pkg/ice_game.js` | `web/src/pkg` not generated | Run `npm run build:wasm` (or `npm run build`) before `vite` |
| `wasm-pack` / linker errors | Missing WASM target | `rustup target add wasm32-unknown-unknown` |
| Local `npm run dev` works but Pages does not | `base` only matters for absolute asset URLs in production | Double-check `vite.config.ts` and the live Pages URL |

## Build artifact notes

- `web/src/pkg/` is **generated** by `wasm-pack` and is gitignored. Always rebuild it in CI and before local web runs.
- `web/dist/` is the deployable static site and is also gitignored.
- Commit `web/package-lock.json` so CI can use `npm ci` reproducibly.
