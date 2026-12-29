# CalCol

**CalCol** is a pure-black, mobile-first scientific calculator and utility suite built with a **Rust frontend compiled to WebAssembly (WASM)** and packaged as an **offline-first Progressive Web App (PWA)** installable directly from the browser on Android, iOS, and desktop.

> **Release Channel:** Alpha (`v0.1.0-alpha.1`)
> **Live Web App & Mobile Install:** https://sadafbabu.github.io/CalCol/

---

## Features

- **Scientific & Standard Calculator (Pure Rust Engine)**
  - Full recursive-descent expression parser supporting operator precedence, parentheses, implicit multiplication (`2π`, `3(4+5)`, `2sin(30)`), unary signs, powers (`xʸ`), percentages (`%`), and factorials (`n!`).
  - Trigonometric (`sin`, `cos`, `tan`, inverse `sin⁻¹/cos⁻¹/tan⁻¹`) with **DEG / RAD** switching, logarithms (`ln`, `log`, `log₂`), roots (`√`, `∛`), constants (`π`, `e`, `τ`), and `Ans`.
  - Floating-point drift cleanup (`0.1 + 0.2 = 0.3`, `sin(30°) = 0.5`).
  - Memory register (`MC`, `MR`, `M+`, `M−`), persistent offline calculation history, tap-to-copy readout, optional tactile haptics, and full physical keyboard shortcuts.
- **Unit Converter**
  - Instant bidirectional conversion across **7 categories**: Length, Mass, Temperature, Data Storage (decimal & binary), Speed, Time, and Area, plus an all-equivalents breakdown.
- **Programmer & Bitwise Calculator**
  - Live synchronized **HEX / DEC / OCT / BIN** display across selectable `BYTE (8)`, `WORD (16)`, `DWORD (32)`, and `QWORD (64)` widths.
  - Bitwise operators (`AND`, `OR`, `XOR`, `NOT`, `<<`, `>>`) and an interactive **Bit Toggle Matrix**.
- **Finance Toolkit**
  - **Loan / EMI**, **Discount & Tax**, and **Tip & Bill Split** calculators.
- **Mobile-First Black Theme & Offline PWA**
  - Pure `#000000` AMOLED black interface designed for thumb-zone mobile ergonomics, safe-area insets, and responsive desktop expansion.
  - Offline Service Worker caching the compiled `.wasm` binary, assets, and manifest so it launches without internet access.

---

## Install on Mobile (Directly from Website)

1. Open **https://sadafbabu.github.io/CalCol/** in your mobile browser.
2. **Android (Chrome / Edge / Brave):** Tap the **Install** button in the top bar (or browser menu `⋮ → Install app`).
3. **iOS (Safari):** Tap **Install** for the quick guide, or tap Safari's **Share** button → **Add to Home Screen** → **Add**.

---

## Local Development (Rust + Trunk)

### Prerequisites
- Rust toolchain (`rustup`) with `wasm32-unknown-unknown` target
- [Trunk](https://trunkrs.dev/) (`cargo install trunk` or prebuilt release binary)

### Commands

```bash
# Add WebAssembly target
rustup target add wasm32-unknown-unknown

# Run Rust engine unit tests
cargo test

# Lint & formatting checks
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings

# Run local development server
trunk serve

# Build optimized production WASM bundle
trunk build --release
```

---

## Release & Branching Policy

- `main` — Tagged alpha/beta/stable releases (deployed to GitHub Pages).
- `main-preview` — Integration & QA staging branch for incoming pull requests.
- `feat/*`, `fix/*` — Short-lived topic branches merged via pull requests.

See [CHANGELOG.md](./CHANGELOG.md) for detailed release history.

## License

MIT — see [LICENSE](./LICENSE).
