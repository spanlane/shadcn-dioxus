---
title: Input Group
description: Add addons, buttons, and helper content to inputs.
section: Components
order: 155
---

<ComponentPreview name="input-group-demo" previewClassName="h-[26rem]" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add input-group
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Make sure `button`, `input`, and `textarea` are installed in your project.</Step>

```bash
shadcn-dioxus add button input textarea
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="input-group" title="src/components/ui/input_group.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use shadcn_dioxus::{InputGroup, InputGroupAddon, InputGroupInput};

#[component]
pub fn Example() -> Element {
    rsx! {
        InputGroup {
            InputGroupInput { placeholder: "Search..." }
            InputGroupAddon {
                Search { class: "size-4", "aria-hidden": "true" }
            }
        }
    }
}
```

## Composition

Use the following composition to build an `InputGroup`:

```text
InputGroup
├── InputGroupInput or InputGroupTextarea
├── InputGroupAddon
├── InputGroupButton
└── InputGroupText
```

## Align

Use the `align` prop on `InputGroupAddon` to position the addon relative to the input.

<Callout icon="info" title="Focus Navigation">
For proper focus management, `InputGroupAddon` should always be placed after `InputGroupInput` or `InputGroupTextarea` in the DOM. Use the `align` prop to visually position the addon (`InlineStart` and `BlockStart` use CSS ordering so Tab focus lands on the input first).
</Callout>

### inline-start

Use `align: InputGroupAddonAlign::InlineStart` to position the addon at the start of the input. This is the default.

<ComponentPreview name="input-group-inline-start" previewClassName="h-48" />

### inline-end

Use `align: InputGroupAddonAlign::InlineEnd` to position the addon at the end of the input.

<ComponentPreview name="input-group-inline-end" previewClassName="h-48" />

### block-start

Use `align: InputGroupAddonAlign::BlockStart` (with `has_block_addon: true` on `InputGroup`) to position the addon above the input or textarea.

<ComponentPreview name="input-group-block-start" previewClassName="h-96" />

### block-end

Use `align: InputGroupAddonAlign::BlockEnd` (with `has_block_addon: true` on `InputGroup`) to position the addon below the input or textarea.

<ComponentPreview name="input-group-block-end" previewClassName="h-[26rem]" />

## Icon

<ComponentPreview name="input-group-icon" previewClassName="h-80" />

## Text

<ComponentPreview name="input-group-text" previewClassName="h-80" />

## Button

<ComponentPreview name="input-group-button" previewClassName="h-72" />

## Tooltip

<ComponentPreview name="input-group-tooltip" previewClassName="h-72" />

## Textarea

<ComponentPreview name="input-group-textarea" previewClassName="h-96" />

## Spinner

<ComponentPreview name="input-group-spinner" previewClassName="h-80" />

## Label

<ComponentPreview name="input-group-label" previewClassName="h-72" />

## Dropdown

<ComponentPreview name="input-group-dropdown" previewClassName="h-56" />

## Button Group

<ComponentPreview name="input-group-button-group" previewClassName="h-48" />

## Kbd

<ComponentPreview name="input-group-kbd" previewClassName="h-40" />

## Custom Input

Add `data-slot="input-group-control"` to a custom `<input>` or `<textarea>` element for unified focus ring styling inside `InputGroup`.

<ComponentPreview name="input-group-custom" previewClassName="h-56" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="input-group-rtl" direction="rtl" previewClassName="h-[30rem]" />

## Accessibility

`InputGroup` connects `InputGroupAddon` clicks to the mounted `InputGroupInput` or `InputGroupTextarea` so clicking static icons or labels focuses the text control, while `InputGroupButton` stops propagation so interactive button actions execute without stealing focus. Always place the input control before its addons in DOM order for predictable keyboard navigation.

## API Reference

### InputGroup

The container that wraps inputs, textareas, and addons.

| Prop | Type | Default |
| --- | --- | --- |
| `has_block_addon` | `bool` | `false` |
| `has_textarea` | `bool` | `false` |
| `disabled` | `bool` | `false` |
| `invalid` | `bool` | `false` |
| `class` | `Option<String>` | `None` |

### InputGroupAddon

Displays icons, text, buttons, or other helper content alongside inputs.

| Prop | Type | Default |
| --- | --- | --- |
| `align` | `InputGroupAddonAlign` (`InlineStart \| InlineEnd \| BlockStart \| BlockEnd`) | `InputGroupAddonAlign::InlineStart` |
| `has_button` | `bool` | `false` |
| `on_click` | `Option<EventHandler<MouseEvent>>` | `None` |
| `class` | `Option<String>` | `None` |

### InputGroupButton

Compact button styled for inline and block addons.

| Prop | Type | Default |
| --- | --- | --- |
| `size` | `InputGroupButtonSize` (`Xs \| Sm \| IconXs \| IconSm`) | `InputGroupButtonSize::Xs` |
| `variant` | `ButtonVariant` | `ButtonVariant::Ghost` |
| `disabled` | `bool` | `false` |
| `on_press` | `Option<EventHandler<()>>` | `None` |
| `class` | `Option<String>` | `None` |

### InputGroupText

Static text or icon label rendered inside `InputGroupAddon`.

| Prop | Type | Default |
| --- | --- | --- |
| `class` | `Option<String>` | `None` |

### InputGroupInput

Borderless replacement for `Input` bound to the enclosing `InputGroup`.

| Prop | Type | Default |
| --- | --- | --- |
| `id` | `Option<String>` | `None` |
| `r#type` | `Option<String>` | `None` |
| `class` | `Option<String>` | `None` |

### InputGroupTextarea

Borderless replacement for `Textarea` bound to the enclosing `InputGroup`.

| Prop | Type | Default |
| --- | --- | --- |
| `id` | `Option<String>` | `None` |
| `rows` | `Option<u32>` | `None` |
| `class` | `Option<String>` | `None` |
