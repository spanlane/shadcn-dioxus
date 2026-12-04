---
title: Dioxus Web
description: Install and configure shadcn-dioxus in a Dioxus Web (WASM) application.
section: Installation
order: 20
---

<Steps>

### Create a Dioxus Web project

```bash
dx new my-app
cd my-app
```

### Add dependencies to `Cargo.toml`

```toml title="Cargo.toml" showLineNumbers
[dependencies]
dioxus = { version = "0.8.0-alpha.4", features = ["web"] }
monoxus = "0.2.3"
tw_merge = "0.1"
```

### Configure Tailwind CSS in `Dioxus.toml`

```toml title="Dioxus.toml" showLineNumbers
[application]
asset_dir = "assets"
tailwind_input = "assets/input.css"
tailwind_output = "assets/tailwind.css"
```

### Initialize `shadcn-dioxus`

```bash
shadcn-dioxus init
shadcn-dioxus add button
```

</Steps>

<Callout type="note">
Link `asset!("/assets/tailwind.css")` in your root `App` component via `document::Link { rel: "stylesheet", href: TAILWIND_CSS }`.
</Callout>
