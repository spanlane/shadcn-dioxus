---
title: Namespaces
description: Reference components from third-party or private registries using @namespace prefixes.
section: Registry
order: 30
---

Register custom namespaces under the `registries` key in `components.json` to install components with `@namespace/item` syntax.

## Configuration

```json title="components.json" showLineNumbers
{
  "registries": {
    "@acme": "https://registry.acme.dev/r/{name}.json"
  }
}
```

## Installing Namespaced Items

```bash
shadcn-dioxus add @acme/data-table
```

The CLI substitutes `{name}` with the requested item slug (`data-table`), validates the payload against `registry-item.json`, and resolves any declared `registryDependencies` recursively.
