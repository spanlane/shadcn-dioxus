---
title: Button
description: Displays a button or a component that looks like a button.
section: Components
order: 35
---

<ComponentPreview name="button-demo" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add button
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="button" title="src/components/ui/button.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant};

#[component]
pub fn Example() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            "Button"
        }
    }
}
```

## Cursor

Tailwind v4 [switched](https://tailwindcss.com/docs/upgrade-guide#buttons-use-the-default-cursor) from `cursor: pointer` to `cursor: default` for the button component.

If you want to keep `cursor: pointer` on interactive buttons, add the following rule to your base CSS file:

```css showLineNumbers title="assets/input.css"
@layer base {
  button:not(:disabled),
  [role="button"]:not(:disabled) {
    cursor: pointer;
  }
}
```

## Size

Use the `size` prop to change the size of the button.

<ComponentPreview name="button-size" />

## Default

<ComponentPreview name="button-default" />

## Outline

<ComponentPreview name="button-outline" />

## Secondary

<ComponentPreview name="button-secondary" />

## Ghost

<ComponentPreview name="button-ghost" />

## Destructive

<ComponentPreview name="button-destructive" />

## Link

<ComponentPreview name="button-link" />

## Icon

<ComponentPreview name="button-icon" />

## With Icon

Add `"data-icon": "inline-start"` or `"data-icon": "inline-end"` to an icon inside a button so the horizontal padding adjusts automatically.

<ComponentPreview name="button-with-icon" />

## Rounded

Use the `rounded-full` class to create a circular or pill-shaped button.

<ComponentPreview name="button-rounded" />

## Spinner

Render a `Spinner` inside a disabled button to communicate an in-progress action. Add `"data-icon": "inline-start"` or `"data-icon": "inline-end"` for optical spacing.

<ComponentPreview name="button-spinner" />

## Button Group

To group related buttons with joined borders, use the `ButtonGroup` component. See the [Button Group](/docs/components/button-group) documentation for more details.

<ComponentPreview name="button-group-demo" />

## As Child

Use the polymorphic `child` callback on `Button` to apply button styles and attributes to another element such as a link. You can also pass `href` directly to render a styled `<a>` element.

<ComponentPreview name="button-as-child" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="button-rtl" direction="rtl" />

## API Reference

### Button

The `Button` component wraps a native `<button>` (or `<a>` when `href` is provided) with consistent styling, pending/disabled state handling, and polymorphic rendering.

| Prop | Type | Default |
| --- | --- | --- |
| `variant` | `ButtonVariant` (`Default`, `Outline`, `Secondary`, `Ghost`, `Destructive`, `Link`) | `ButtonVariant::Default` |
| `size` | `ButtonSize` (`Default`, `Xs`, `Sm`, `Lg`, `Icon`, `IconXs`, `IconSm`, `IconLg`) | `ButtonSize::Default` |
| `r#type` | `ButtonType` (`Button`, `Submit`, `Reset`) | `ButtonType::Button` |
| `disabled` | `bool` | `false` |
| `pending` | `bool` | `false` |
| `href` | `Option<String>` | `None` |
| `on_press` | `Option<EventHandler<()>>` | `None` |
| `on_click` | `Option<EventHandler<MouseEvent>>` | `None` |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` |
| `class` | `Option<String>` | `None` |

Use `button_variants(variant, size, class)` when you need the computed button classes directly on a custom element.

## Accessibility

- Renders a semantic `<button>` element (or `<a>` when `href` is set) with full keyboard activation via `Enter` and `Space`.
- Icon-only buttons (`ButtonSize::Icon`, `IconXs`, `IconSm`, `IconLg`) should include an explicit `aria-label` describing the action.
- Disabled and pending states prevent duplicate activation and expose clear focus and disabled styling.
