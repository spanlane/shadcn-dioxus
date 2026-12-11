---
title: Native Select
description: A styled native HTML select element with consistent design system integration.
section: Components
order: 80
---

<Callout variant="info" icon="info">
For a custom-styled dropdown select with keyboard typeahead and popper positioning, see the [Select](/docs/components/select) component.
</Callout>

<ComponentPreview name="native-select-demo" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add native-select
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="native-select" title="src/components/ui/native_select.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{NativeSelect, NativeSelectOption};

#[component]
pub fn Example() -> Element {
    rsx! {
        NativeSelect { "aria-label": "Select a fruit",
            NativeSelectOption { value: "", "Select a fruit" }
            NativeSelectOption { value: "apple", "Apple" }
            NativeSelectOption { value: "banana", "Banana" }
            NativeSelectOption { value: "blueberry", "Blueberry" }
            NativeSelectOption { value: "pineapple", "Pineapple" }
        }
    }
}
```

## Composition

### Simple

Options placed directly under `NativeSelect`:

```text
NativeSelect
├── NativeSelectOption
├── NativeSelectOption
├── NativeSelectOption
└── NativeSelectOption
```

### With groups

Use `NativeSelectOptGroup` to organize options into labeled categories:

```text
NativeSelect
├── NativeSelectOptGroup
│   ├── NativeSelectOption
│   └── NativeSelectOption
└── NativeSelectOptGroup
    ├── NativeSelectOption
    └── NativeSelectOption
```

## Groups

Use `NativeSelectOptGroup` to organize options into categories.

<ComponentPreview name="native-select-groups" />

## Disabled

Add `disabled: true` to `NativeSelect` to disable the control and dim its wrapper and icon.

<ComponentPreview name="native-select-disabled" />

## Invalid

Pass `"aria-invalid": "true"` (or place `NativeSelect` inside an invalid [`Field`](/docs/components/field)) to show validation error styling.

<ComponentPreview name="native-select-invalid" />

## Sizes

Switch between `NativeSelectSize::Default` and `NativeSelectSize::Sm`.

<ComponentPreview name="native-select-sizes" />

## Native Select vs Select

- Use `NativeSelect` for native browser behavior, minimal overhead, or platform-native mobile pickers.
- Use [`Select`](/docs/components/select) for custom dropdown styling, rich item content, animations, or complex interactions.

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="native-select-rtl" direction="rtl" />

## Accessibility

`NativeSelect` renders a real HTML `<select>` element with a decorative trailing chevron (`aria-hidden="true"`). Always associate it with a visible `<Label>` / `<FieldLabel>` or provide an `"aria-label"` attribute. When placed inside a [`Field`](/docs/components/field), `id`, `aria-describedby`, `aria-invalid`, and `disabled` state synchronize automatically.

## API Reference

### NativeSelect

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `id` | `Option<String>` | `None` | Explicit element `id` forwarded to `<select>` (auto-linked inside `Field`). |
| `size` | `NativeSelectSize` | `NativeSelectSize::Default` | Visual height variant (`Default` or `Sm`). |
| `disabled` | `bool` | `false` | Disables the `<select>` and applies disabled wrapper styling. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the outer `.cn-native-select-wrapper`. |

### NativeSelectOption

Renders a styled `<option>` element. Accepts standard `<option>` attributes such as `value`, `disabled`, and `selected`, plus `class`.

### NativeSelectOptGroup

Renders a styled `<optgroup>` element. Accepts standard `<optgroup>` attributes such as `label` and `disabled`, plus `class`.
