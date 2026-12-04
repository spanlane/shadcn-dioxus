---
title: Theming
description: Customize colors, radii, and dark mode tokens using Tailwind CSS v4 and OKLCH CSS variables.
section: Get Started
order: 30
---

`shadcn-dioxus` uses Tailwind CSS v4 `@theme inline` mappings backed by OKLCH CSS custom properties so light and dark themes switch without recompiling Rust code.

## Semantic Tokens

Components style surfaces and text through semantic pairs (`--background` / `--foreground`, `--primary` / `--primary-foreground`, `--muted` / `--muted-foreground`, `--destructive`, `--border`, `--ring`).

```css title="assets/input.css" showLineNumbers
:root {
  --radius: 0.625rem;
  --background: oklch(1 0 0);
  --foreground: oklch(0.145 0 0);
  --primary: oklch(0.205 0 0);
  --primary-foreground: oklch(0.985 0 0);
  --border: oklch(0.922 0 0);
  --ring: oklch(0.708 0 0);
}

.dark {
  --background: oklch(0.145 0 0);
  --foreground: oklch(0.985 0 0);
  --primary: oklch(0.922 0 0);
  --primary-foreground: oklch(0.205 0 0);
  --border: oklch(1 0 0 / 10%);
  --ring: oklch(0.556 0 0);
}
```

## Tailwind v4 Mapping

Expose the CSS variables to Tailwind utility classes using `@theme inline`:

```css title="assets/input.css" showLineNumbers
@theme inline {
  --color-background: var(--background);
  --color-foreground: var(--foreground);
  --color-primary: var(--primary);
  --color-primary-foreground: var(--primary-foreground);
  --color-border: var(--border);
  --color-ring: var(--ring);
  --radius-md: calc(var(--radius) - 2px);
}
```

<Callout type="tip">
Keep token overrides inside your app's `assets/input.css` so component files stay clean and easy to update from the registry.
</Callout>
