---
title: registry-item.json
description: Schema reference for an individual component or utility payload in a shadcn-dioxus registry.
section: Registry
order: 50
---

Each item served under `/r/styles/<style>/<name>.json` conforms to `registry-item.json`.

## Example

```json title="registry-item.json" showLineNumbers
{
  "$schema": "https://shadcn-dioxus-site.gocoder7.workers.dev/schema/registry-item.json",
  "name": "button",
  "type": "registry:ui",
  "title": "Button",
  "description": "Displays a button or a component that looks like a button.",
  "dependencies": ["monoxus@0.4.2"],
  "registryDependencies": ["utils"],
  "files": [
    {
      "path": "ui/button.rs",
      "type": "registry:ui",
      "content": "use dioxus::prelude::*;\n"
    }
  ]
}
```

## Fields

| Field | Required | Description |
| --- | --- | --- |
| `name` | Yes | Kebab-case item slug. |
| `type` | Yes | Item category (`registry:ui`, `registry:lib`, `registry:style`, `registry:theme`). |
| `dependencies` | No | Cargo crate dependencies required by the item. |
| `registryDependencies` | No | Other registry item names installed before this item. |
| `files` | Yes | Source files with relative `path`, `type`, and UTF-8 `content`. |
