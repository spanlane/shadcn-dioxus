---
title: Radio Group
description: A set of checkable buttons—known as radio buttons—where no more than one of the buttons can be checked at a time.
section: Components
order: 175
---

<ComponentPreview name="radio-group-demo" description="Interactive RadioGroup with multiple options and associated labels." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add radio-group
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="radio-group" title="src/components/ui/radio_group.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Label, RadioGroup, RadioGroupItem};

#[component]
pub fn Example() -> Element {
    rsx! {
        RadioGroup { default_value: "option-one",
            div { class: "flex items-center gap-3",
                RadioGroupItem { id: "option-one", value: "option-one" }
                Label { r#for: "option-one", "Option One" }
            }
            div { class: "flex items-center gap-3",
                RadioGroupItem { id: "option-two", value: "option-two" }
                Label { r#for: "option-two", "Option Two" }
            }
        }
    }
}
```

## Composition

Use the following composition to build a `RadioGroup`:

```text
RadioGroup
├── RadioGroupItem
└── RadioGroupItem
```

## Description

Pair radio group items with `Field`, `FieldContent`, `FieldLabel`, and `FieldDescription`.

<ComponentPreview name="radio-group-description" />

## Choice Card

Wrap a horizontal `Field` in `FieldLabel` (`has_field: true`) for clickable card-style selection.

<ComponentPreview name="radio-group-choice-card" />

## Fieldset

Use `FieldSet` and `FieldLegend` to group radio items with a heading and description.

<ComponentPreview name="radio-group-fieldset" />

## Disabled

Use `disabled: true` on individual `RadioGroupItem` elements and their wrapping `Field`.

<ComponentPreview name="radio-group-disabled" />

## Invalid

Pass `invalid: Some(true)` on `RadioGroup` and `invalid: true` on `Field` to display validation styling.

<ComponentPreview name="radio-group-invalid" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="radio-group-rtl" direction="rtl" />

## API Reference

### RadioGroup

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `value` | `Option<String>` | `None` | Controlled selected option value. |
| `default_value` | `Option<String>` | `None` | Initial uncontrolled selected value. |
| `on_value_change` | `Option<EventHandler<String>>` | `None` | Called whenever the selected item changes. |
| `orientation` | `Option<RadioGroupOrientation>` | `None` | Layout orientation (`Horizontal` or `Vertical`). |
| `dir` | `Option<Direction>` | Inherited | Overrides text and keyboard direction (`Ltr` or `Rtl`). |
| `loop_focus` | `bool` | `true` | Wraps arrow-key focus from the last item back to the first. |
| `disabled` | `bool` | `false` | Disables all items in the group. |
| `required` | `bool` | `false` | Marks the group as required for form validation. |
| `read_only` | `bool` | `false` | Prevents user changes while keeping the group focusable. |
| `invalid` | `Option<bool>` | `None` | Marks the group and its items invalid (`aria-invalid="true"`). |
| `name` | `Option<String>` | `None` | Form field name for native form submission. |
| `class` | `Option<String>` | `None` | Additional CSS classes merged onto the container. |

### RadioGroupItem

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `value` | `String` | Required | Unique value submitted when this item is selected. |
| `id` | `Option<String>` | `None` | Element ID paired with `Label` or `FieldLabel` via `r#for`. |
| `disabled` | `bool` | `false` | Disables this individual radio button. |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Custom trigger renderer receiving merged ARIA attributes. |
| `class` | `Option<String>` | `None` | Additional CSS classes merged onto the radio control. |

## Accessibility

- Implements the WAI-ARIA Radio Group pattern with `role="radiogroup"`, `role="radio"`, and `aria-checked`.
- Supports roving keyboard navigation with `ArrowUp`, `ArrowDown`, `ArrowLeft`, and `ArrowRight`, respecting text direction (`dir`) and `loop_focus`.
- Propagates `aria-invalid="true"` from an invalid `RadioGroup` onto each `RadioGroupItem`.
