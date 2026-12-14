---
title: registry.json
description: Schema reference for the top-level registry manifest file.
section: Registry
order: 40
---

`registry.json` declares the catalog of items published by a registry.

## Example

```json title="registry.json" showLineNumbers
{
  "$schema": "https://shadcn-dioxus-site.gocoder7.workers.dev/schema/registry.json",
  "name": "shadcn-dioxus",
  "homepage": "https://shadcn-dioxus-site.gocoder7.workers.dev",
  "items": [
    {
      "name": "button",
      "type": "registry:ui",
      "title": "Button",
      "description": "Displays a button or a component that looks like a button."
    }
  ]
}
```

## Fields

| Field | Required | Description |
| --- | --- | --- |
| `name` | Yes | Machine-readable registry identifier. |
| `homepage` | Yes | Canonical URL of the registry documentation or source. |
| `items` | Yes | Array of registry item descriptors conforming to `registry-item.json`. |
