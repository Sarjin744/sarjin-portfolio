# Security Policy & Architecture

## Security Posture Overview

This portfolio is a static-hosted **Rust + WebAssembly + WebGPU** application with no backend runtime, no third-party JavaScript frameworks, no external CDNs, and zero analytics or tracking.

---

## Core Security Controls

### 1. Memory Safety & WebAssembly Sandbox
- Core rendering, animation, and DOM orchestration are written in safe Rust (`0` `unsafe` blocks in `src/`), compiled to `wasm32-unknown-unknown`.
- All WebAssembly execution runs inside the browser's linear-memory sandbox.
- `console_error_panic_hook` is gated behind the optional `debug-hooks` Cargo feature and omitted from default release builds so internal source paths and panic traces are not exposed in production.

### 2. XSS & HTML Injection Prevention
- **Zero `innerHTML` sinks**: All text content is written exclusively through DOM `set_text_content`, and child clearing uses `clear_children` (`set_text_content(Some(""))`) instead of `set_inner_html`.
- **No inline scripts**: The WASM entrypoint is loaded from an external self-hosted ES module (`web/app.js`), eliminating inline `<script>` execution.

### 3. Safe URL Handling & External Link Isolation
- `sanitize_href` in `src/portfolio.rs` validates every `href` against an explicit allowlist:
  - Internal fragment anchors (`#...`)
  - HTTPS external URLs (`https://...` without whitespace or control characters)
  - Valid `mailto:` addresses
  - Rejects `javascript:`, `data:`, `vbscript:`, cleartext `http://`, and malformed schemes (falling back to `#`).
- External links enforce `target="_blank"`, `rel="noopener noreferrer"`, and `referrerpolicy="no-referrer"` to prevent reverse tabnabbing and referrer leakage.

### 4. Content Security Policy (CSP)
`web/index.html` enforces a strict meta CSP with zero `'unsafe-inline'` and zero `'unsafe-eval'`:

```text
default-src 'none';
script-src 'self' 'wasm-unsafe-eval';
style-src 'self';
img-src 'self' data:;
font-src 'self';
connect-src 'self';
base-uri 'none';
form-action 'none';
object-src 'none';
```

- `'wasm-unsafe-eval'` permits WebAssembly module compilation/instantiation (`sarjin_portfolio_bg.wasm`) without enabling JavaScript `eval()`.
- Server-side HTTP headers in `web/_headers` additionally enforce `frame-ancestors 'none'` and `upgrade-insecure-requests`.

### 5. HTTP Security Headers & Permissions
Production edge/HTTP responses (`web/_headers`) configure:
- `Strict-Transport-Security: max-age=31536000; includeSubDomains; preload`
- `X-Content-Type-Options: nosniff`
- `X-Frame-Options: DENY`
- `Referrer-Policy: strict-origin-when-cross-origin`
- `Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=(), interest-cohort=()`
- `Cross-Origin-Opener-Policy: same-origin`
- `Cross-Origin-Resource-Policy: same-origin`

### 6. HTTPS & Secure Context Requirements
- Production deployment **must** be served over **HTTPS**.
- WebGPU (`navigator.gpu`) is restricted by browsers to Secure Contexts (`https://` in production, `http://localhost` / `http://127.0.0.1` for local development). When WebGPU is unavailable, the renderer falls back cleanly to a local Canvas2D context without transmitting data externally.

### 7. Secrets, Telemetry & Dependencies
- **No secrets in frontend**: No API keys, tokens, credentials, or `.env` files are bundled or referenced in client code.
- **No analytics or tracking**: Zero cookies, localStorage telemetry, fingerprinting, or third-party trackers.
- **Dependency hygiene**: Minimal crate graph pinned via `Cargo.lock` (`wgpu` with only `webgpu` + `wgsl` features, `wasm-bindgen`, `bytemuck`, `web-sys`, `js-sys`). Update `Cargo.lock` and audit with `cargo audit` before production releases.

---

## Reporting a Vulnerability

If you discover a security issue in this repository, please open a private security advisory on GitHub (`https://github.com/Sarjin744`) or contact the maintainer directly rather than disclosing exploit details publicly before a fix is published.
