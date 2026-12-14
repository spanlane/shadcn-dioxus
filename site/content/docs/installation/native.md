---
title: Dioxus Native
description: Configure shadcn-dioxus and Monoxus primitives for Blitz Native targets.
section: Installation
order: 40
---

<Callout variant="note" title="Dual-Target Native Bootstrap" icon="info">
Blitz Native requires `#[oxidase::main]` so `oxidase` can bind the native `BaseDocument` via `HostedRootWrapper`, provide the ambient `Document` context, and bridge VSync `RedrawRequested` and window lifecycle events. On Web (`wasm32`), `#[oxidase::main]` passes straight through to `dioxus::launch(App)`.
</Callout>

<Steps>

### Configure `Cargo.toml` dependencies and features

Add `dioxus`, `monoxus`, `oxidase`, and `tw_merge` along with dual-target `web` / `native` features:

```toml title="Cargo.toml" showLineNumbers
[features]
default = ["web"]
web = ["dioxus/web"]
native = ["dioxus/native", "monoxus/native", "oxidase/native"]
# Crate mode: add `shadcn-dioxus = "0.2.2"` below and append `"shadcn-dioxus/native"` to `native`.

[dependencies]
dioxus = "0.8.0-alpha.4"
monoxus = "0.4.2"
oxidase = "0.4.15"
tw_merge = "0.1"
# shadcn-dioxus = "0.2.2"
```

### Pin `[patch.crates-io]` in workspace root

Cargo requires `[patch.crates-io]` to live in the **workspace root** `Cargo.toml`. Until our upstream Blitz and Stylo PRs land in crates.io releases, pin these 6 `spanlane/blitz` (`spanlane-main-v0.3.14`) and 11 `spanlane/stylo` (`spanlane-stylo-v0.25.0-dogfood.1`) crates:

```toml title="Cargo.toml" showLineNumbers
[patch.crates-io]
blitz-shell = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
blitz-dom = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
blitz-traits = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
blitz-paint = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
dioxus-native = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
dioxus-native-dom = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
stylo = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
stylo_traits = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
stylo_atoms = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
stylo_static_prefs = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
stylo_dom = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
selectors = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
servo_arc = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
stylo_malloc_size_of = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
to_shmem = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
to_shmem_derive = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
stylo_derive = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
```

### Annotate `fn main()` with `#[oxidase::main]`

```rust title="src/main.rs" showLineNumbers
use dioxus::prelude::*;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[oxidase::main]
fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        main { class: "min-h-screen bg-background text-foreground p-8",
            h1 { class: "text-2xl font-bold", "Hello Blitz Native" }
        }
    }
}
```

### Initialize and run

```bash
shadcn-dioxus init -t native
shadcn-dioxus add button

# Run via Dioxus CLI
dx serve --native --no-default-features --features native

# Or run directly with Cargo
cargo run --no-default-features --features native
```

</Steps>

<Callout variant="tip" title="Custom Window Configuration (launch_cfg)" icon="info">
If you need custom `dioxus_native::launch_cfg` window attributes instead of `#[oxidase::main]`, wire `oxidase::launch::{ensure_document_context, bind_host_redraw_requester, step_hosted_frame, HostedRootWrapper}` in your native host wrapper. See `examples/playground/main.rs` in the `shadcn-dioxus` repository for a complete dual-host reference.
</Callout>
