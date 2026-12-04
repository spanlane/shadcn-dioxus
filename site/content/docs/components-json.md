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
  "$schema": "https://shadcn-dioxus.com/schema/components.json",
  "style": "new-york",
  "tailwind": {
    "css": "assets/input.css",
    "baseColor": "neutral",
    "cssVariables": true
  },
  "iconLibrary": "lucide",
  "aliases": {
    "components": "src/components",
    "ui": "src/components/ui",
    "utils": "src/utils"
  },
  "registries": {}
}
```

## Key Fields

### `style`

Selects the visual preset used when fetching component items from the registry (for example `new-york` or `default`).

### `tailwind`

- `css`: Path to your Tailwind v4 CSS entry file.
- `baseColor`: Neutral palette seed (`neutral`, `slate`, `stone`, `zinc`, `gray`).
- `cssVariables`: When `true`, components reference OKLCH CSS custom properties (`--background`, `--foreground`, `--primary`, etc.).

### `aliases`

Maps logical slots (`components`, `ui`, `utils`) to Rust module directories in your crate. The CLI writes files into these locations and updates `mod.rs` declarations.

### `registries`

Optional map of custom `@namespace` registry URLs. See [Registry Namespaces](/docs/registry/namespace) for details.
