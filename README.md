<p align="center">
  <img src="https://raw.githubusercontent.com/spanlane/shadcn-dioxus/main/assets/icon.svg" alt="shadcn-dioxus logo" width="160" height="160" />
</p>

<h1 align="center">shadcn-dioxus</h1>

<p align="center">
  <strong>Beautifully designed, accessible components for Dioxus built on Monoxus primitives.</strong>
</p>

<p align="center">
  <a href="https://crates.io/crates/shadcn-dioxus"><img src="https://img.shields.io/crates/v/shadcn-dioxus.svg" alt="Crates.io" /></a>
  <a href="https://docs.rs/shadcn-dioxus"><img src="https://docs.rs/shadcn-dioxus/badge.svg" alt="docs.rs" /></a>
  <a href="https://github.com/spanlane/shadcn-dioxus/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License" /></a>
</p>

---

Styled, accessible UI component library for Dioxus (`0.8.0-alpha.4`) designed to pair Tailwind-style utility styling with headless primitives from [`monoxus`](https://github.com/spanlane/monoxus).

## Status

Early-stage scaffold crate. The repository currently exports an initial `button` component (`Button`, `ButtonProps`) and playground scaffold while the broader component catalog is built out over [`monoxus`](https://github.com/spanlane/monoxus).

## Features

- `default = []`: Web (WASM) target with zero native renderer dependencies.
- `native`: Enables Blitz Native rendering support via `dioxus-native` and `oxidase/native`.

## Related Crates

- [`monoxus`](https://github.com/spanlane/monoxus) — Headless accessible Dioxus UI primitives.
- [`ui-sdk`](https://github.com/spanlane/ui-sdk) — Pure-Rust `#![no_std]` headless UI kernel.

## License

Licensed under the [MIT License](https://github.com/spanlane/shadcn-dioxus/blob/main/LICENSE).
