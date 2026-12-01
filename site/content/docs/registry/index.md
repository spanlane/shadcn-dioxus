---
title: Registry
description: Distribute custom Dioxus components, styles, and utilities via the shadcn-dioxus static JSON registry protocol.
section: Registry
order: 10
---

The `shadcn-dioxus` registry is a static JSON distribution format compatible with any HTTP host or CDN (including Cloudflare Workers Static Assets and GitHub Pages).

## What You Can Distribute

- **UI Components** (`registry:ui`): Self-contained Rust component modules.
- **Libraries & Utilities** (`registry:lib`): Shared helpers like `cn` or icon sets.
- **Styles & Themes** (`registry:style`, `registry:theme`): CSS token sets and presets.

## Explore

- [Getting Started](/docs/registry/getting-started) — Build and publish a static registry.
- [Namespaces](/docs/registry/namespace) — Configure `@company` or community registries in `components.json`.
- [registry.json](/docs/registry/registry-json) — Top-level registry manifest schema.
- [registry-item.json](/docs/registry/registry-item-json) — Individual item payload schema.
