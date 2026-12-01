---
title: Getting Started
description: Build static registry JSON artifacts with xtask and serve them with CORS enabled.
section: Registry
order: 20
---

<Steps>

### Generate static registry payloads

From the `shadcn-dioxus` workspace root, run `xtask` to compile all registry items and JSON schemas:

```bash
cargo run -p xtask -- build-registry --output site/public/r
```

This outputs `site/public/r/index.json`, per-style item files under `site/public/r/styles/<style>/<name>.json`, and JSON Schema files under `site/public/schema/`.

### Serve with CORS headers

Ensure `/r/*` responses include `Access-Control-Allow-Origin: *` and handle `OPTIONS` preflight requests so CLI tools and external playgrounds can fetch items directly.

### Install from your registry

```bash
shadcn-dioxus add https://example.com/r/styles/new-york/button.json
```

</Steps>
