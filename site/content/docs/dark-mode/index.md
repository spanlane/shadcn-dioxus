---
title: Dark Mode
description: Add light and dark theme toggling to your Dioxus application.
section: Dark Mode
order: 10
---

`shadcn-dioxus` toggles dark mode via the `.dark` class on the root element and Tailwind CSS v4's `@custom-variant dark (&:is(.dark *));` directive.

## Target Guides

- [Web & Fullstack](/docs/dark-mode/web) — Hydration-safe `localStorage` persistence and pre-paint script to avoid FOUC.
- [Blitz Native](/docs/dark-mode/native) — Reactive theme class binding on the native root container.
