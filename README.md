# ice-rust-game-terminal

A small **text-based game engine** written in Rust. Play natively in the terminal, or in the browser via **WebAssembly** and a **Vite** frontend — suitable for static hosting such as GitHub Pages.

## Features

- Room / exit / item / inventory world model
- Command parser (`look`, `go`/`n|s|e|w`, `take`, `drop`, `inventory`, `help`, `quit`)
- Shared `Game` API for native and WASM
- Demo adventure (airlock → corridor → storage / ops)
- Vite terminal UI that loads the WASM engine

## Prerequisites

- [Rust](https://rustup.rs/) (stable)
- `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/): `cargo install wasm-pack`
- Node.js 20+ and npm

## Native play

```bash
cargo run --bin play
```

Or from the repo root:

```bash
npm run play
```

## Web (local)

```bash
cd web
npm install
npm run dev
```

From the repo root after `cd web && npm install` once:

```bash
npm run dev
```

Open the URL Vite prints (usually `http://localhost:5173/ice-rust-game-terminal/`). The path includes the GitHub Pages `base` prefix.

Production build:

```bash
npm run build
npm run preview
```

## Project layout

| Path | Role |
|------|------|
| `src/engine/` | Core engine (world, commands, game loop) |
| `src/demo.rs` | Sample rooms and items |
| `src/bin/play.rs` | Native REPL |
| `src/lib.rs` | Library + `JsGame` WASM exports |
| `web/` | Vite + TypeScript terminal UI |
| `docs/DEPLOY.md` | GitHub Pages deployment guide |

## Deploy to GitHub Pages

See **[docs/DEPLOY.md](docs/DEPLOY.md)** for prerequisites, base-path configuration, the GitHub Actions workflow, and troubleshooting.
