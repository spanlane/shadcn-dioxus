---
title: CLI
description: Initialize your project and add registry components with the shadcn-dioxus command-line tool.
section: Get Started
order: 40
---

The `shadcn-dioxus` CLI scaffolds `components.json`, installs shared utilities, and fetches component source files from the official or custom registries.

## Installation

```bash
cargo install shadcn-dioxus-cli
```

## Commands

### `init`

Creates `components.json`, writes `src/lib/utils.rs`, and configures your Tailwind v4 stylesheet.

```bash
shadcn-dioxus init
```

### `add`

Downloads one or more components and their registry dependencies into your configured `ui` directory.

```bash
shadcn-dioxus add button
```

Pass `--overwrite` to replace existing local files or `--yes` to skip interactive prompts.

### `diff`

Compares your local component source files against the upstream registry version to inspect updates before applying them.

```bash
shadcn-dioxus diff button
```
