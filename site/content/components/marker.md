---
title: Marker
description: Displays an inline status, system note, bordered row, or labeled separator in a conversation.
section: Components
order: 70
---

<ComponentPreview name="marker-demo" previewClassName="h-auto theme-blue" />

The `Marker` component displays inline conversation markers such as status updates, system notes, bordered rows, and labeled separators. Compose it with [`Message`](/docs/components/message) in a conversation thread.

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add marker
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="marker" title="src/components/ui/marker.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus_icons::lucide::Check;
use shadcn_dioxus::Marker;
```

```rust showLineNumbers
rsx! {
    Marker::Root {
        Marker::Icon { Check { class: "size-4", "aria-hidden": "true" } }
        Marker::Content { "Explored 4 files" }
    }
}
```

## Composition

Use the following composition to build a marker:

```text
Marker
├── MarkerIcon
└── MarkerContent
```

## Features

- Inline marker, bordered row, and labeled separator variants
- Decorative icon slot hidden from assistive technology by default
- Polymorphic root via `child` for link and button markers
- Pairs with the `.shimmer` utility class for streaming status text
- Customizable styling through the `class` prop on every part

## Variants

Use `variant` to switch between an inline marker, bordered row, and labeled separator.

<ComponentPreview name="marker-variants" previewClassName="h-auto theme-blue" />

| Variant | Description |
| --- | --- |
| `Default` | An inline marker for status, notes, and actions. |
| `Border` | A default marker with a bottom border under the row. |
| `Separator` | A centered label with divider lines on each side. |

## Status

Set `role: "status"` and include a [`Spinner`](/docs/components/spinner) for streaming or in-progress markers so updates are announced.

<ComponentPreview name="marker-status" previewClassName="h-auto theme-blue" />

## Shimmer

Add the `shimmer` utility class to `MarkerContent` for an animated streaming-text effect. The `.shimmer` utility ships with the base stylesheet and respects `prefers-reduced-motion`.

<ComponentPreview name="marker-shimmer" previewClassName="h-auto theme-blue" />

## Separator

Use `MarkerVariant::Separator` for labeled dividers, such as dates or section breaks, in a conversation.

<ComponentPreview name="marker-separator" previewClassName="h-auto theme-blue" />

## Border

Use `MarkerVariant::Border` for status rows that keep the default marker alignment while separating consecutive entries.

<ComponentPreview name="marker-border" previewClassName="h-auto theme-blue" />

## With Icon

Use `MarkerIcon` to render an icon alongside the content. Add `class: "flex-col"` on `Marker` to stack the icon above the content.

<ComponentPreview name="marker-icon" previewClassName="h-auto theme-blue" />

## Links and Buttons

Turn a marker into a clickable link or button by passing a `child` callback on `Marker`.

<ComponentPreview name="marker-button" previewClassName="h-auto theme-blue" />

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Marker, MarkerContent};

#[component]
pub fn MarkerLinkExample() -> Element {
    rsx! {
        Marker {
            child: Callback::new(move |attrs: Vec<Attribute>| {
                rsx! {
                    a { href: "#pull-request", ..attrs,
                        MarkerContent { "View the pull request" }
                    }
                }
            }),
        }
    }
}
```

## Activity Group

Compose separator, bordered, and shimmering status markers to summarize multi-step activity inside a thread.

<ComponentPreview name="marker-group" previewClassName="h-auto theme-blue" />

## Accessibility

`Marker` is presentational by default. Choose the semantic role based on intent rather than relying on a single default.

### Status and Progress

For streaming or progress markers such as "Thinking..." or a running tool, set `role: "status"` so assistive technology announces the update as it appears. `Marker` forwards `role` to the underlying element.

```rust showLineNumbers
Marker { role: "status",
    MarkerIcon { Spinner {} }
    MarkerContent { "Compacting conversation" }
}
```

### Labeled Separators

A separator that carries text, such as a date or a section label, needs no ARIA role. The divider lines are decorative CSS pseudo-elements, and the text is announced as ordinary content.

```rust showLineNumbers
Marker { variant: MarkerVariant::Separator,
    MarkerContent { "Today" }
}
```

<Callout>
Do not add `role="separator"` to a labeled divider. A separator takes its accessible name from `aria-label`, not from its text, and its contents are treated as presentational, so the visible label would not be announced. Reserve `role="separator"` for a divider with no meaningful text.
</Callout>

### Bordered Markers

A bordered marker keeps the same semantics as the default marker. The bottom border is decorative, so choose `role: "status"`, `child`, or no role based on the marker's purpose.

### Decorative Icons

`MarkerIcon` already sets `aria-hidden="true"`, so the adjacent `MarkerContent` carries the accessible meaning. For an icon-only marker, provide `"aria-label"` on `Marker` or include visible text so it is not announced as empty.

```rust showLineNumbers
Marker { "aria-label": "Synced",
    MarkerIcon { Check { class: "size-4" } }
}
```

### Interactive Markers

When a marker navigates or triggers an action, render it as a real `<a>` or `<button>` through the `child` callback so it receives keyboard focus and exposes the proper interactive role.

## API Reference

### Marker

The root marker element. The module also exports `marker_variants(variant, class)` for composing marker styles onto custom elements.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `variant` | `MarkerVariant` | `MarkerVariant::Default` | Layout variant (`Default`, `Border`, or `Separator`). |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Polymorphic render callback for rendering a `<button>`, `<a>`, or custom element. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the root element. |

### MarkerIcon

A decorative icon slot hidden from assistive technology with `aria-hidden="true"`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the icon slot. |

### MarkerContent

The marker text content slot.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the content slot. |
