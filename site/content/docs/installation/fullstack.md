---
title: Dioxus Fullstack
description: Install and configure shadcn-dioxus with Dioxus Fullstack SSR and SSG.
section: Installation
order: 30
---

Dioxus Fullstack renders components on the server and hydrates them in WebAssembly. All `shadcn-dioxus` components and `monoxus` primitives are SSR-safe when browser APIs are gated behind `#[cfg(target_arch = "wasm32")]`.

<Steps>

### Configure `Cargo.toml` features

```toml title="Cargo.toml" showLineNumbers
[features]
default = []
web = ["dioxus/web"]
server = ["dioxus/server"]

[dependencies]
dioxus = { version = "0.8.0-alpha.4", features = ["fullstack", "router"] }
monoxus = "0.4.2"
tw_merge = "0.1"
```

### Initialize the project

```bash
shadcn-dioxus init -t fullstack
shadcn-dioxus add button
```

Pass `--force` when running `shadcn-dioxus init -t fullstack` over an existing `dx new` project to overwrite starter template files; otherwise `init` preserves your `src/main.rs` body and wires `mod components;` and `mod lib;` automatically (`mod hooks;` is added automatically when you install a hook-backed component such as `shadcn-dioxus add sidebar`).

### Verify both server and WASM builds

```bash
cargo check --features server
cargo check --features web --target wasm32-unknown-unknown
```

</Steps>
