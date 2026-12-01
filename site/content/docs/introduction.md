---
title: Introduction
description: Accessible, copy-pasteable UI components for Dioxus built on Monoxus primitives and Tailwind CSS v4.
section: Get Started
order: 10
---

**shadcn-dioxus** is a collection of accessible, composable UI components for [Dioxus](https://dioxuslabs.com) built on top of [Monoxus](https://monoxus.com) headless primitives and Tailwind CSS v4.

Unlike a traditional component library, you own the component source code. Copy components directly into your project with the CLI or by hand, then customize tokens, markup, and behavior without fighting opaque wrappers.

## Design Principles

- **Open Code**: Components live in your workspace so you can inspect, audit, and tailor every line of RSX and Tailwind utility classes.
- **Accessible Primitives**: Interactive behavior, keyboard navigation, focus management, and WAI-ARIA attributes are powered by `monoxus`.
- **Cross-Target Ready**: Built for Dioxus Web, Fullstack, and Blitz Native with shared semantic tokens.
- **Typed Registry**: Every component and style is described by a versioned JSON schema (`components.json`, `registry.json`, `registry-item.json`).

## Next Steps

- Follow the [Installation](/docs/installation) guide to configure your Dioxus project.
- Review [components.json](/docs/components-json) to customize paths, styles, and icon libraries.
- Browse the [Components](/docs/components) catalog starting with [Button](/docs/components/button).
