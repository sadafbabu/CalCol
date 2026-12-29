# Changelog

All notable changes to **CalCol** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0-alpha.3] - 2026-12-29

### Changed
- Minimal top bar with History and a dedicated app-update/reload icon. Calculator modes share one bottom navigation on all screen sizes; installation remains available from the History drawer when not standalone.
- Refined monochrome calculator key hierarchy, readable secondary labels, and keyboard focus. The compact portrait layout remains full-viewport; short landscape or zoomed views can scroll without clipping controls.
- Manual reload checks for a new service worker, activates a waiting release and reloads after controller change. Offline or failed update checks leave the active app open; calculation history and memory are not cleared.

### Fixed
- Precache the actual Trunk-generated CSS, JS and WASM at service-worker installation; select a consistent release shell, scope caching to CalCol, and avoid deleting unrelated applications' caches.
- History/install dialogs return keyboard focus and support Escape and Tab containment. Physical keyboard uses current calculator state rather than mount-time callbacks.

- Scientific calculator preserves tiny nonzero quantities (e.g. elementary charge), treats exact trig quadrants separately, rejects nonfinite intermediate calculations/oversized expressions, and uses conservative textbook-form recognition.
- Finance uses a numerically stable loan denominator and rejects nonfinite totals; programmer shifts clamp before casting; converters reject nonfinite derived values.

### Tests
- Added focused Rust math edge-case tests and Node-based regression tests for offline shell installation, app updates, failures and cache isolation.

## [0.1.0-alpha.2] - 2026-12-28

### Added
- **Natural Textbook LaTeX Engine (`src/engine/latex.rs`)**: Real-time Rust AST-to-LaTeX converter rendering stacked fractions (`\frac{a}{b}`), radicals (`\sqrt{...}`, `\sqrt[3]{...}`), exponents (`x^{n}`), trigonometric/logarithmic notation, scientific notation (`\times 10^{n}`), and Casio-style `\square` placeholders while typing.
- **Exact Symbolic & Surd Solver (`S⇔D`)**: Automatically recognizes exact rational fractions (`1/3`, `-3/4`), multiples of `\pi` (`\frac{\pi}{4}`), and exact surds (`\frac{\sqrt{2}}{2}`, `\frac{\sqrt{3}}{2}`, `\sqrt{3}`) with one-tap **`S⇔D`** toggling between exact textbook form and decimal readout.
- **One-Tap LaTeX Copy (`TeX`)**: Copy formatted LaTeX directly from the LCD status bar.
- **Offline KaTeX Asset Caching**: Service Worker caches KaTeX CSS, JS, and math fonts for offline LaTeX rendering with a clean fallback when uncached.

### Changed
- **Casio ClassWiz CW Inspired Layout**: Redesigned keypad into a 6×3 dual-legend `SHIFT` scientific deck + 5×4 lower keypad (`7 8 9 DEL AC` / `× ÷ + −` / `×10ˣ Ans EXE`) modeled after Casio fx-991CW ergonomics.
- **Zero-Scroll Full-Viewport Fit (`100dvh`)**: Strict viewport-locked layout so the top bar, LaTeX LCD, complete scientific + numeric keypad, and bottom navigation fit cleanly on mobile and desktop screens without vertical scrolling.
- **Monochrome Black · Grey · White Hardware Theme**: Pure `#000000` black chassis, matte charcoal/graphite keys, crisp `#F4F4F6` white `EXE` & active states, and matching monochrome PWA icons.

## [0.1.0-alpha.1] - 2026-12-28

### Added
- Initial Rust WebAssembly (`Yew 0.21 CSR` + `Trunk`) calculator PWA release with Scientific Calculator, Unit Converter, Programmer Calculator, Finance Toolkit, CI checks, and GitHub Pages deployment.
