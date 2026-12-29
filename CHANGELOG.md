# Changelog

All notable changes to **CalCol** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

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
