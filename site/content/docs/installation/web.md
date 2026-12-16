---
title: Dioxus Web
description: Install and configure shadcn-dioxus in a Dioxus Web (WASM) application.
section: Installation
order: 20
---

<Steps>

### Create a Dioxus Web project

```bash
dx new my-app
cd my-app
```

### Add dependencies to `Cargo.toml`

For CLI copy-paste mode, add `dioxus`, `monoxus`, and `tw_merge`:

```toml title="Cargo.toml" showLineNumbers
[dependencies]
dioxus = { version = "0.8.0-alpha.4", features = ["web"] }
monoxus = "0.4.2"
tw_merge = "0.1"
```

If you prefer library crate mode instead of copying component source, depend on `shadcn-dioxus = "0.2.3"` directly:

```toml title="Cargo.toml" showLineNumbers
[dependencies]
dioxus = { version = "0.8.0-alpha.4", features = ["web"] }
shadcn-dioxus = { version = "0.2.3", default-features = false, features = ["core", "forms"] }
```

### Configure Tailwind CSS in `Dioxus.toml`

```toml title="Dioxus.toml" showLineNumbers
[application]
asset_dir = "assets"
tailwind_input = "assets/input.css"
tailwind_output = "assets/tailwind.css"
```

### Wire `src/main.rs`

Use standard `dioxus::launch(App)` and link the compiled Tailwind stylesheet in your root component:

```rust title="src/main.rs" showLineNumbers
use dioxus::prelude::*;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        main { class: "min-h-screen bg-background text-foreground p-8",
            h1 { class: "text-2xl font-bold", "Hello shadcn-dioxus" }
        }
    }
}
```

### Initialize `shadcn-dioxus`

```bash
shadcn-dioxus init -t web
shadcn-dioxus add button
```

Pass `--force` when running `shadcn-dioxus init -t web` over an existing `dx new` project to overwrite starter template files; otherwise `init` preserves your `src/main.rs` body and wires `mod components;` and `mod lib;` automatically (`mod hooks;` is added automatically when you install a hook-backed component such as `shadcn-dioxus add sidebar`).

</Steps>

<Callout variant="note" icon="info">
Dioxus Web requires zero extra bootstrap, zero direct `oxidase` dependency, and zero `[patch.crates-io]` overrides. If you add the `chart` or `data-table` components, include optional `chartoxus = "0.1.4"` or `tabloxus = "0.1.0"` in `Cargo.toml`.
</Callout>
