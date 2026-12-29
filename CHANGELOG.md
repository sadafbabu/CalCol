# Changelog

All notable changes to **CalCol** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0-alpha.1] - 2026-12-28

### Added
- **Rust WebAssembly Frontend (`Yew 0.21 CSR` + `Trunk`)**: Complete client-side calculator suite compiled directly from Rust to `wasm32-unknown-unknown`.
- **Scientific & Standard Calculator**: Recursive-descent parser & evaluator with `DEG`/`RAD` modes, `2nd` inverse functions, memory registers (`MC`, `MR`, `M+`, `M−`), `Ans`, floating-point precision formatting, persistent offline history sheet, and keyboard support.
- **Unit Converter**: 7 measurement categories (Length, Mass, Temperature, Data, Speed, Time, Area) with instant swap and all-equivalents table.
- **Programmer Calculator**: Synchronized `HEX`, `DEC`, `OCT`, `BIN` readout, 8/16/32/64-bit word widths, bitwise operators, and interactive bit-toggle grid.
- **Finance Toolkit**: Loan/EMI calculator, Discount & Tax calculator, and Tip & Bill Split calculator.
- **Mobile-First AMOLED Black UI**: Pure `#000000` black theme, thumb-zone keypad & bottom tab navigation, safe-area insets, and desktop two-column expansion.
- **Installable Offline PWA**: `manifest.webmanifest`, offline Service Worker (`sw.js`), high-contrast PNG & maskable icons, iOS Apple Touch Icon, and in-app install button + iOS guide modal.
- **Engineering & CI/CD**: Automated Rust unit test suite (`cargo test`), Clippy/Rustfmt CI workflow, and GitHub Pages WASM deployment workflow.
