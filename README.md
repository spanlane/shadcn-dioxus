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

`shadcn-dioxus` (`0.2.2`) is a Base UI-first component catalog for Dioxus (`0.8.0-alpha.4`) that pairs Tailwind CSS v4 styling with headless, accessible primitives from [`monoxus`](https://github.com/spanlane/monoxus).

## Consumption Modes

### 1. CLI Copy-Paste Mode (Recommended)

Scaffold configuration, Tailwind v4 tokens, and copy-pasteable component source directly into your crate with `shadcn-dioxus-cli`:

```bash
cargo install shadcn-dioxus-cli
shadcn-dioxus init -t web      # or: -t fullstack | -t native
shadcn-dioxus add button dialog
```

### 2. Library Crate Mode (Optional)

Add `shadcn-dioxus` directly as a Cargo dependency and enable only the component domains you need:

```toml
[dependencies]
dioxus = { version = "0.8.0-alpha.4", features = ["web"] }
shadcn-dioxus = { version = "0.2.2", default-features = false, features = ["core", "forms"] }
```

Optional sibling crates for charts and data tables:

- `chartoxus = "0.1.1"` — Charting primitives backing the `chart` component (`charts` feature).
- `tabloxus = "0.1.0"` — Headless table engine backing `data-table` (`data` feature).

### Cargo Features

| Feature | Description |
| --- | --- |
| `default` | Enables `all` (Web/WASM compatible with zero native renderer dependencies). |
| `all` | Enables `core`, `forms`, `overlays`, `navigation`, `data`, `charts`, and `blocks`. |
| `core` | Core UI components (button, card, badge, alert, avatar, separator, etc.). |
| `forms` | Form inputs, controls, validation fields, select, combobox, and pickers. |
| `overlays` | Dialog, alert dialog, sheet, drawer, popover, tooltip, hover card, and sonner. |
| `navigation` | Navigation menu, dropdown menu, context menu, menubar, command, tabs, and sidebar. |
| `data` | Data table (`tabloxus`), pagination, calendar, and data display components. |
| `charts` | Chart container, tooltip, legend, and `chartoxus` integration. |
| `blocks` | Full-page layout and application blocks. |
| `native` | Enables Blitz Native rendering via `dioxus-native`, `monoxus/native`, and `oxidase/native`. |

## Target Setup: Web (WASM) vs. Blitz Native

### Web (WASM)

Dioxus Web requires **zero extra bootstrap**: no direct `oxidase` dependency, no `#[oxidase::main]` macro, and no `[patch.crates-io]` overrides.

```toml
# Cargo.toml
[dependencies]
dioxus = { version = "0.8.0-alpha.4", features = ["web"] }
monoxus = "0.4.2"
tw_merge = "0.1"
```

```rust
// src/main.rs
use dioxus::prelude::*;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        // Your app UI
    }
}
```

### Blitz Native

Blitz Native requires `oxidase = "0.4.15"`, the `#[oxidase::main]` bootstrap attribute, the `native` feature set, and workspace-root `[patch.crates-io]` overrides until upstream Blitz/Stylo patches land on crates.io:

```toml
# Cargo.toml (workspace root)
[features]
default = ["web"]
web = ["dioxus/web"]
native = ["dioxus/native", "monoxus/native", "oxidase/native"]

[dependencies]
dioxus = "0.8.0-alpha.4"
monoxus = "0.4.2"
oxidase = "0.4.15"
tw_merge = "0.1"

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

```rust
// src/main.rs
use dioxus::prelude::*;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[oxidase::main]
fn main() {
    dioxus::launch(App);
}
```

On Web, `#[oxidase::main]` passes straight through to `dioxus::launch(App)`. If you need custom `dioxus_native::launch_cfg` window configuration, wire `oxidase::launch::HostedRootWrapper` and host redraw/document hooks manually (see `examples/playground/main.rs`).

## Related Crates

- [`monoxus`](https://github.com/spanlane/monoxus) — Headless accessible Dioxus UI primitives.
- [`ui-sdk`](https://github.com/spanlane/ui-sdk) — Pure-Rust `#![no_std]` headless UI kernel.
- [`oxidase`](https://github.com/spanlane/oxidase) — Cross-host DOM/browser runtime bridge for Dioxus Web and Blitz Native.
- [`chartoxus`](https://github.com/spanlane/chartoxus) — Composable Dioxus charting primitives.
- [`tabloxus`](https://github.com/spanlane/tabloxus) — Headless Dioxus data table engine.

## License

Licensed under the [MIT License](https://github.com/spanlane/shadcn-dioxus/blob/main/LICENSE).
