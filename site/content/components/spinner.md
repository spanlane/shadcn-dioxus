---
title: Spinner
description: An indicator that can be used to show a loading state.
section: Components
order: 95
---

<ComponentPreview
  name="spinner-demo"
  description="Animated Spinner indicator paired with an Item surface."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add spinner
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="spinner" title="src/components/ui/spinner.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::Spinner;

#[component]
pub fn Example() -> Element {
    rsx! {
        Spinner {}
    }
}
```

## Customization

You can replace the default inline SVG spinner geometry in `src/components/ui/spinner.rs` with any icon while keeping `role="status"`, `aria-label="Loading"`, and `animate-spin`:

```rust showLineNumbers title="src/components/ui/spinner.rs"
use dioxus::prelude::*;
use dioxus_icons::lucide::Loader;
use shadcn_dioxus::cn;

#[component]
pub fn Spinner(#[props(default, into)] class: Option<String>) -> Element {
    rsx! {
        Loader {
            role: "status",
            aria_label: "Loading",
            class: cn(["size-4 animate-spin", class.as_deref().unwrap_or_default()]),
        }
    }
}
```

## Size

Use `size-*` utility classes to change the size of the spinner.

<ComponentPreview name="spinner-size" />

## Color

Use `text-*` utility classes to change the stroke color of the spinner.

<ComponentPreview name="spinner-color" />

## Button

Add a spinner to a `Button` to indicate a loading state. Pass `"data-icon": "inline-start"` before the label or `"data-icon": "inline-end"` after the label.

<ComponentPreview name="spinner-button" />

## Badge

Add a spinner to a `Badge` to indicate a loading state. Pass `"data-icon": "inline-start"` before the label or `"data-icon": "inline-end"` after the label.

<ComponentPreview name="spinner-badge" />

## Input Group

<ComponentPreview name="spinner-input-group" />

## Empty

<ComponentPreview name="spinner-empty" />

## Item

<ComponentPreview name="spinner-item" />

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="spinner-rtl" direction="rtl" />

## API Reference

| Component | Key Props | Description |
|---|---|---|
| `Spinner` | `class`, `attributes` | Inline animated `<svg>` loading indicator (`size-4 animate-spin` by default) forwarding SVG and global HTML attributes. |

## Accessibility

`Spinner` renders an inline `<svg>` directly with `role="status"` and `aria-label="Loading"` (without `aria-hidden="true"`), allowing assistive technologies to announce loading states. Override `aria_label` when a more specific status message is appropriate.
