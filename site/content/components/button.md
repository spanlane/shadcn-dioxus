---
title: Button
description: Displays a button or a component that looks like a button.
section: Components
order: 35
---

<ComponentPreview name="button-demo" description="Interactive Button component rendered with Tailwind CSS v4 tokens across variants and sizes." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="button" title="src/components/ui/button.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonSize, ButtonType, ButtonVariant};

#[component]
pub fn Example() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Sm,
            r#type: ButtonType::Button,
            "Click me"
        }
    }
}
```

<Callout type="note">
`Button` wraps `monoxus::Button`, emits `data-slot="button"`, `data-variant`, and `data-size`, and supports `ButtonVariant` (`Default`, `Outline`, `Secondary`, `Ghost`, `Destructive`, `Link`), `ButtonSize` (`Default`, `Xs`, `Sm`, `Lg`, `Icon`, `IconXs`, `IconSm`, `IconLg`), `ButtonType`, `disabled`, `pending`, `href`, `gui_test_id`, and polymorphic `child`.
</Callout>

### Notes

Pass custom Tailwind utility classes via `class` or reuse `button_variants(variant, size, class)` when styling custom elements.

## Accessibility

### Notes

Uses `monoxus::Button` backed by a native `<button>` (or `<a>` when `href` is set) so keyboard activation (`Enter` and `Space`), disabled/pending states, and focus indicators work across Web and Blitz Native.

## Documentation Shortcode Example

When authoring component docs, shortcodes inside fenced code blocks are rendered as literal code and are not expanded:

```markdown
<ComponentPreview name="ignored-in-fence" />
```
