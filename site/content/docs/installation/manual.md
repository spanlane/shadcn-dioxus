---
title: Manual Installation
description: Add shadcn-dioxus utilities, CSS tokens, and components to your crate without the CLI.
section: Installation
order: 50
---

If you prefer not to run the CLI, you can copy utilities and components directly into your project.

<Steps>

### Add crate dependencies

```toml title="Cargo.toml" showLineNumbers
[dependencies]
dioxus = "0.8.0-alpha.4"
monoxus = "0.4.2"
tw_merge = "0.1"
```

### Add the `cn` class-merging helper

Create `src/utils.rs` and copy the `cn` helper:

```rust title="src/utils.rs" showLineNumbers
use tw_merge::tw_merge;

pub fn cn(classes: &[&str]) -> String {
    let joined = classes
        .iter()
        .copied()
        .filter(|c| !c.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    tw_merge!(joined)
}
```

### Add OKLCH CSS tokens

Import Tailwind CSS v4 and define `:root` / `.dark` custom properties in `assets/input.css` as documented in [Theming](/docs/theming).

### Copy components

Copy any component's source from the **Manual** tab on its documentation page into `src/components/ui/`.

</Steps>

<Callout variant="note" icon="info">
Targeting Blitz Native? See the [Dioxus Native](/docs/installation/native) guide for the required `oxidase = "0.4.15"` dependency, `#[oxidase::main]` entry point, and workspace-root `[patch.crates-io]` entries.
</Callout>
