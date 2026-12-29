# CalCol

**CalCol** is a monochrome **black · grey · white**, **Casio ClassWiz CW-inspired** scientific calculator and utility suite built with a **Rust frontend compiled to WebAssembly (WASM)**, featuring **live Natural Textbook LaTeX rendering**, textbook fraction/surd recognition (`S⇔D`), a **zero-scroll `100dvh` mobile-first layout**, and full **offline PWA installability**.

> **Release Channel:** Alpha (`v0.1.0-alpha.3`)
> **Live Web App & Mobile Install:** https://sadafbabu.github.io/CalCol/

---

## Features

- **Casio ClassWiz CW Natural Textbook Display (LaTeX + Exact `S⇔D`)**
  - Pure Rust AST-to-LaTeX renderer (`src/engine/latex.rs`) displaying stacked fractions, radicals, exponents, functions, scientific notation, and live `\square` input boxes via KaTeX (cached offline).
  - Recognized textbook forms for rational fractions (`\frac{1}{3}`), `\pi` multiples (`\frac{\pi}{4}`), and surds (`\sin(45^\circ) = \frac{\sqrt{2}}{2}`, `\cos(30^\circ) = \frac{\sqrt{3}}{2}`) with instant **`S⇔D`** textbook-form/decimal switching. The form is inferred from a floating-point result, not a general symbolic algebra proof.
  - One-tap **TeX** button to copy real LaTeX output.
- **Zero-Scroll Casio CW Hardware Ergonomics**
  - 6×3 dual-legend `SHIFT` scientific deck (`a/b`, `√□`, `x²`, `x□`, `S⇔D`, `sin/cos/tan`, `ln/log`, `π`, `e`, `n!`, `M+/M−/MR/MC`) + 5×4 lower keypad (`7–9 DEL AC`, `× ÷ + −`, `×10ˣ Ans EXE`).
  - Compact portrait layouts fit the viewport; short, zoomed or landscape layouts permit safe scrolling instead of clipping keys.
- **Complete Utility Suite**
  - **Units**: 7 measurement categories with instant swap & all-equivalents breakdown.
  - **Programmer**: Synchronized `HEX / DEC / OCT / BIN` across 8/16/32/64-bit widths, bitwise ops, and interactive bit toggles.
  - **Finance**: Loan/EMI, Discount & Tax, and Tip & Bill Split calculators.
- **Monochrome Black · Grey · White Offline PWA**
  - Pure `#000000` black chassis, matte grey keys, crisp white `EXE` & active controls, and offline Service Worker caching `.wasm`, icons, and KaTeX assets.

---

## Install on Mobile (Directly from Website)

1. Open **https://sadafbabu.github.io/CalCol/** in your mobile browser.
2. **Android (Chrome / Edge / Brave):** Open **History → Install app** (or browser menu `⋮ → Install app`).
3. **iOS (Safari):** Open **History → Install app** for the guide, or Safari **Share → Add to Home Screen → Add**.

---

## App updates

Use the circular update icon beside History to check for a new installed PWA release and reload. If offline or a check fails, CalCol keeps the current version open. History and memory are kept; the active view may reset after a deliberate reload. The app shell is precached as a versioned bundle; network-hosted fonts and KaTeX assets are best-effort with a plain-text fallback.

## Local Development (Rust + Trunk)

```bash
rustup target add wasm32-unknown-unknown
cargo test
node --test tests/pwa.test.mjs
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
trunk serve
trunk build --release
```

## License

MIT — see [LICENSE](./LICENSE).
