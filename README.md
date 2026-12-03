# SARJIN C — AI-Assisted Software Developer | Application Developer Portfolio

Personal portfolio for **SARJIN C**, focused on building applications, software products, and web applications using modern development technologies and AI coding agents—powered by a **Rust + WebAssembly + WebGPU** rendering engine with a lightweight HTML/CSS shell.

---

## Key Architecture & Features

- **GPU-Accelerated Rendering (`src/renderer.rs`)**: Uses `wgpu` (`WebGPU`) with custom WGSL shaders for atmospheric depth, mouse-following lighting, optical glass refraction, and depth-layered particles, with automatic fallback to an allocation-free `Canvas2D` renderer when WebGPU is unavailable (`?renderer=2d` to test).
- **60+ FPS & 120+ Hz Adaptive Pacing (`src/animation.rs`)**: Clamped frame deltas, exponential pointer/scroll smoothing, `visibilitychange` background pause, `prefers-reduced-motion` support, and automatic quality scaling (`High` → `Balanced` → `Eco`) across device capabilities.
- **Zero-Layout-Thrashing Interactions (`src/portfolio.rs`, `src/input.rs`)**: Caches element geometry on mount/resize only, driving magnetic buttons, subtle 3D card perspective, hover spotlight lighting, section reveals, and active navigation tracking with RAII `ListenerGuard` cleanup.
- **Responsive Single Codebase (`web/style.css`)**: Adapts fluidly across desktop, laptop, tablet, and mobile (`320px+`) with reduced particle budgets on smaller screens, touch-friendly `44px+` controls, and a collapsible mobile navigation drawer.
- **Centralized Portfolio Data (`src/portfolio.rs`)**: All profile, skills, real GitHub project cards (with domain filtering and lazy-mounted inspector modal), education, and contact links live in `PortfolioData::load()`.
- **Security Hardening ([SECURITY.md](./SECURITY.md))**: Strict Content Security Policy (`script-src 'self' 'wasm-unsafe-eval'`, zero `'unsafe-inline'`), `innerHTML`-free DOM updates, `https://`/`mailto:`/`#` URL allowlisting (`sanitize_href`), externalized `web/app.js`, and production HTTP security headers in `web/_headers`.

---

## Project Structure

```text
sarjin-portfolio/
├── Cargo.toml         # Rust crate manifest & release size optimizations
├── Cargo.lock         # Pinned dependency lockfile
├── build.sh           # Cloudflare Pages Linux build & wasm-opt script
├── wrangler.toml      # Cloudflare Pages configuration (output: web/)
├── README.md
├── SECURITY.md        # Security architecture, CSP, and HTTPS guidelines
├── .gitignore
├── src/
│   ├── main.rs        # WASM entrypoint, RAF lifecycle, visibility/unload cleanup
│   ├── renderer.rs    # RenderBackend abstraction (WebGPU + Canvas2D fallback)
│   ├── animation.rs   # Frame pacing, adaptive quality tiers, viewport scaling
│   ├── particles.rs   # Pre-allocated GPU particle simulation
│   ├── portfolio.rs   # Centralized PortfolioData, DOM shell, debug HUD, modal
│   └── input.rs       # RAII ListenerGuard, pointer/scroll/DPR/media tracking
├── web/
│   ├── index.html     # Lightweight HTML shell with strict meta CSP
│   ├── app.js         # Thin ES module WASM bootstrap
│   ├── style.css      # Responsive dark-glass styles & reduced-motion rules
│   └── _headers       # Production HTTP security headers & WASM MIME type
└── assets/
    ├── projects/
    └── profile/
```

---

## Prerequisites (Local Development)

- **Rust** (`stable`) with `wasm32-unknown-unknown` target:
  ```sh
  rustup target add wasm32-unknown-unknown
  ```
- **`wasm-bindgen-cli`** matching `Cargo.toml` (`0.2.130`):
  ```sh
  cargo install wasm-bindgen-cli --version 0.2.130
  ```
- **Binaryen `wasm-opt`** (optional, for release `.wasm` size optimization)
- **Python 3** (or any static HTTP server) to serve `web/`.

---

## Build & Run Locally

1. Compile Rust to optimized WebAssembly:
   ```sh
   cargo build --target wasm32-unknown-unknown --release
   ```
2. Generate stripped ES module bindings in `web/pkg/`:
   ```sh
   wasm-bindgen --target web --remove-name-section --remove-producers-section --out-dir web/pkg --out-name sarjin_portfolio target/wasm32-unknown-unknown/release/sarjin-portfolio.wasm
   ```
3. *(Optional)* Optimize `.wasm` binary size with `wasm-opt`:
   ```sh
   wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals web/pkg/sarjin_portfolio_bg.wasm -o web/pkg/sarjin_portfolio_bg.wasm
   ```
4. Serve `web/` locally over HTTP:
   ```sh
   python -m http.server 8080 --directory web
   ```
5. Open `http://localhost:8080` in a WebGPU-capable browser.
   - Append `?debug=1` (or build with `--features perf-debug`) to view the performance debug HUD (FPS, frame time, active renderer, WebGPU availability, DPR). Debug mode is disabled by default in production.
   - Append `?renderer=2d` to test the Canvas2D fallback path.

---

## Editing Portfolio Content

Update `PortfolioData::load()` inside `src/portfolio.rs` to edit your bio, skills, projects, education, or contact links, then rebuild `web/pkg/`.

---

## Cloudflare Deployment (Free Plan)

- **Build command**: `bash build.sh`
- **Deploy command**: `npx wrangler deploy` (via `[assets] directory = "./web"` in `wrangler.toml`)
- **Production branch**: `main` (auto-deploys on push)
- **Security & MIME headers**: Applied automatically from `web/_headers` over HTTPS (static asset requests are free and unlimited).
