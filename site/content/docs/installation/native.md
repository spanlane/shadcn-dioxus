---
title: Dioxus Native
description: Configure shadcn-dioxus and Monoxus primitives for Blitz Native targets.
section: Installation
order: 40
---

`shadcn-dioxus` supports Dioxus Native (Blitz) by enabling the `native` feature on `monoxus` and `shadcn-dioxus-registry`.

<Steps>

### Enable the `native` feature in `Cargo.toml`

```toml title="Cargo.toml" showLineNumbers
[features]
native = ["monoxus/native"]

[dependencies]
dioxus = "0.8.0-alpha.4"
monoxus = "0.2.3"
tw_merge = "0.1"
```

### Build and run

```bash
dx serve --native
```

</Steps>

<Callout type="note">
Blitz Native parses standard CSS custom properties and Tailwind utility classes generated from `assets/input.css`.
</Callout>
