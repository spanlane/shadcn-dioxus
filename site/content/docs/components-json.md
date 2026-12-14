---
title: components.json
description: Configuration schema for the shadcn-dioxus CLI, styles, Tailwind CSS, and module aliases.
section: Get Started
order: 20
---

`components.json` configures how the `shadcn-dioxus` CLI resolves target paths, style presets, CSS variables, and custom registries in your Dioxus project.

## Example Configuration

```json title="components.json" showLineNumbers
{
  "$schema": "https://shadcn-dioxus-site.gocoder7.workers.dev/schema/components.json",
  "style": "nova",
  "tailwind": {
    "css": "assets/input.css",
    "baseColor": "neutral",
    "cssVariables": true
  },
  "iconLibrary": "lucide",
  "aliases": {
    "components": "crate::components",
    "utils": "crate::lib::utils",
    "ui": "crate::components::ui",
    "lib": "crate::lib",
    "hooks": "crate::hooks",
    "srcRoot": "src"
  },
  "registries": {}
}
```

## Key Fields

### `style`

Selects the visual preset used when fetching component items from the registry (for example `nova`, `vega`, `maia`, `lyra`, `mira`, `luma`, `sera`, or `rhea`).

### `tailwind`

- `css`: Path to your Tailwind v4 CSS entry file.
- `baseColor`: Neutral palette seed (`neutral`, `slate`, `stone`, `zinc`, `gray`).
- `cssVariables`: When `true`, components reference OKLCH CSS custom properties (`--background`, `--foreground`, `--primary`, etc.).

### `aliases`

Maps logical slots (`components`, `utils`, `ui`, `lib`, `hooks`) to Rust module paths (`crate::*`) rooted under `srcRoot` (default `"src"`). The CLI writes files into these locations and updates crate-root and `mod.rs` declarations.

### `registries`

Optional map of custom `@namespace` registry URLs. See [Registry Namespaces](/docs/registry/namespace) for details.
