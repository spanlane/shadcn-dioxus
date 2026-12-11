---
title: Typography
description: Styles for headings, paragraphs, lists, blockquotes, tables, and inline code using Tailwind CSS v4 utilities.
section: Components
order: 115
---

We do not ship a standalone typography component by default. This page demonstrates how to apply Tailwind CSS v4 utility classes directly to semantic HTML elements in your RSX views.

<ComponentPreview
  name="typography-demo"
  className="[&_.preview]:h-auto!"
  hide_code="true"
/>

## h1

<ComponentPreview name="typography-h1" />

## h2

<ComponentPreview name="typography-h2" />

## h3

<ComponentPreview name="typography-h3" />

## h4

<ComponentPreview name="typography-h4" />

## p

<ComponentPreview name="typography-p" />

## blockquote

<ComponentPreview name="typography-blockquote" />

## table

<ComponentPreview name="typography-table" />

## list

<ComponentPreview name="typography-list" />

## Inline code

<ComponentPreview name="typography-inline-code" />

## Lead

<ComponentPreview name="typography-lead" />

## Large

<ComponentPreview name="typography-large" />

## Small

<ComponentPreview name="typography-small" />

## Muted

<ComponentPreview name="typography-muted" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview
  name="typography-rtl"
  direction="rtl"
  className="[&_.preview]:h-auto!"
/>

## Accessibility

Use semantic heading elements (`h1` through `h4`) in logical hierarchy without skipping levels so document outlines remain navigable for screen readers and keyboard users. Prefer logical directional utilities (`border-s-2`, `ps-6`, `ms-6`, `text-start`) so typographic rhythm adapts cleanly to both LTR and RTL layouts.
