---
title: Installation
description: How to install dependencies and structure a Dioxus application for shadcn-dioxus.
section: Installation
order: 10
---

<Callout variant="note" title="Web vs. Blitz Native" icon="info">
Dioxus Web (`dioxus 0.8.0-alpha.4`) uses zero extra bootstrap: call `dioxus::launch(App)` directly with no direct `oxidase` dependency and no `[patch.crates-io]` overrides. Blitz Native requires `#[oxidase::main]`, `oxidase = "0.4.15"`, and temporary workspace-root `[patch.crates-io]` overrides for Blitz and Stylo.
</Callout>

Choose the guide matching your Dioxus target platform:

- [Dioxus Web](/docs/installation/web) — Client-side WASM applications with `dx serve --web`.
- [Dioxus Fullstack](/docs/installation/fullstack) — SSR and static site generation with `dioxus/fullstack`.
- [Dioxus Native](/docs/installation/native) — Blitz Native desktop and mobile targets.
- [Manual Installation](/docs/installation/manual) — Add dependencies, CSS tokens, and components without the CLI.

## Quick CLI Scaffold

Install the CLI and scaffold a project template for your target platform:

```bash
cargo install shadcn-dioxus-cli
shadcn-dioxus init -t web        # Dioxus Web (WASM)
shadcn-dioxus init -t fullstack  # Dioxus Fullstack (SSR + hydration)
shadcn-dioxus init -t native     # Dioxus Blitz Native
```

## Prerequisites

- Rust toolchain (`edition = "2024"`)
- Dioxus CLI (`dx`) `0.8.0-alpha.4` or newer
- Tailwind CSS v4 (handled automatically by `dx` when `tailwind_input` is set in `Dioxus.toml`)
